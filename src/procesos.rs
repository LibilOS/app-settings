//! Qué está en uso ahora: memoria y procesador de cada app, y la lista de procesos.
use crate::sistema::{fichas, salida};
use libilos_kit::{emitir, json, leer_json, Value, R};
use std::{collections::HashMap, fs, path::Path, sync::Mutex, time::{Duration, Instant}};

/// /proc, o una carpeta que lo imita en los ensayos.
fn raiz() -> std::path::PathBuf {
    std::env::var_os("LIBILOS_PROC").map_or("/proc".into(), Into::into)
}
struct Proceso { pid: u32, inicio: u64, ticks: u64, memoria: u64, nombre: String, orden: String, grupo: String, mio: bool }
fn lee(p: impl AsRef<Path>) -> String {
    fs::read(p).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default()
}
/// [inicio, tiempo de procesador] de /proc/N/stat. El nombre puede llevar espacios y paréntesis.
fn cuenta(s: &str) -> Option<(u64, u64)> {
    let c: Vec<&str> = s.rsplit_once(')')?.1.split_whitespace().collect();
    // Ya terminó y solo falta que lo recojan.
    if c.first() == Some(&"Z") { return None }
    let k = |i: usize| c.get(i)?.parse::<u64>().ok();
    Some((k(19)?, k(11)? + k(12)?))
}
fn memoria(d: &Path) -> u64 {
    // PSS reparte lo compartido entre quienes lo usan; de los procesos ajenos solo se sabe lo que no es compartido.
    let kb = |t: String, k: &str| t.lines().find_map(|l| l.strip_prefix(k)?.split_whitespace().next()?.parse::<u64>().ok());
    if let Some(n) = kb(lee(d.join("smaps_rollup")), "Pss:") {
        return n * 1024;
    }
    let t: Vec<u64> = lee(d.join("statm")).split_whitespace().filter_map(|x| x.parse().ok()).collect();
    t.get(1).unwrap_or(&0).saturating_sub(*t.get(2).unwrap_or(&0)) * 4096
}
fn procesos() -> Vec<Proceso> {
    use std::os::unix::fs::MetadataExt;
    let yo = fs::metadata("/proc/self").map(|m| m.uid()).unwrap_or(u32::MAX);
    fs::read_dir(raiz()).into_iter().flatten().flatten().filter_map(|p| {
        let (d, pid) = (p.path(), p.file_name().to_str()?.parse().ok()?);
        let orden = lee(d.join("cmdline"));
        if orden.is_empty() { return None } // Hilos del kernel.
        let (inicio, ticks) = cuenta(&lee(d.join("stat")))?;
        let b = orden.split('\0').next().unwrap_or_default().split(' ').next().unwrap_or_default().rsplit('/').next().unwrap_or_default().trim_end_matches(':').to_string();
        Some(Proceso { pid, inicio, ticks, memoria: memoria(&d), nombre: b, grupo: lee(d.join("cgroup")).trim().to_string(), mio: p.metadata().is_ok_and(|m| m.uid() == yo), orden })
    }).collect()
}
/// La app a la que pertenece un proceso, por su propia orden o por el grupo en que se abrió.
fn app_de(orden: &str, grupo: &str, ident: impl Fn(&str) -> Option<String>, abierta: impl Fn(&str) -> Option<String>) -> Option<String> {
    let g = grupo.rsplit('/').next().unwrap_or_default();
    // Los servicios siguen aunque su app se cierre: no son la app abierta.
    if !g.ends_with(".scope") { return None }
    if let Some(k) = orden.split("/libilos/apps/").nth(1) {
        return ident(k.split(['/', ' ', '\0']).next()?);
    }
    let b = orden.split(['\0', ' ']).next()?.rsplit('/').next()?;
    if let Some(k) = b.strip_prefix("libilos-").and_then(|x| x.strip_suffix("-nucleo")) {
        if let Some(i) = ident(k) { return Some(i) }
    }
    if let Some(k) = g.strip_prefix("app-flatpak-") {
        return Some(format!("{}.desktop", k.trim_end_matches(".scope").rsplit_once('-')?.0));
    }
    abierta(g)
}
/// El identificador de una app propia, por el nombre de su carpeta.
fn ident(k: &str) -> Option<String> {
    if k.is_empty() || k.contains("..") { return None }
    leer_json(&Path::new("/usr/share/libilos/apps").join(k).join("app.json"))["id"].as_str().map(|i| format!("{i}.desktop"))
}
/// La app con que se abrió un grupo: systemd guarda la orden. Se pregunta una vez por grupo.
fn abierta(g: &str) -> Option<String> {
    static VISTOS: Mutex<Option<HashMap<String, Option<String>>>> = Mutex::new(None);
    if !g.starts_with("run-") { return None }
    let mut v = VISTOS.lock().unwrap_or_else(|x| x.into_inner());
    v.get_or_insert_default().entry(g.into()).or_insert_with(|| salida("systemctl", &["--user", "show", "-P", "Description", g]).ok().and_then(|t| Some(t.split_whitespace().rfind(|x| x.ends_with(".desktop"))?.rsplit('/').next()?.to_string()))).clone()
}
type Grupos = HashMap<String, Vec<(u32, u64)>>;
struct Antes { hora: Instant, ticks: HashMap<(u32, u64), u64>, total: (u64, u64), grupos: Grupos }
static ANTES: Mutex<Option<Antes>> = Mutex::new(None);
/// [en uso, todo] en ticks de todos los núcleos.
fn total() -> (u64, u64) {
    let t = lee(raiz().join("stat"));
    let l: Vec<u64> = t.lines().next().unwrap_or_default().split_whitespace().skip(1).take(8).filter_map(|x| x.parse().ok()).collect();
    let s: u64 = l.iter().sum();
    (s - l.get(3).unwrap_or(&0) - l.get(4).unwrap_or(&0), s)
}
pub fn publicar() -> R {
    let (l, t, hora, f) = (procesos(), total(), Instant::now(), fichas());
    let mut a = ANTES.lock().unwrap_or_else(|x| x.into_inner());
    // Porcentaje de todo el procesador. La primera vez no hay con qué comparar.
    let pasado = a.as_ref().map(|x| t.1.saturating_sub(x.total.1)).filter(|d| *d > 0);
    let uso = |p: &Proceso| -> Option<f64> { Some(p.ticks.saturating_sub(*a.as_ref()?.ticks.get(&(p.pid, p.inicio))?) as f64 * 100.0 / pasado? as f64) };
    let yo = std::process::id();
    let mut m: HashMap<String, (u64, f64)> = HashMap::new();
    let mut grupos = Grupos::new();
    let mut v = vec![];
    for p in &l {
        let k = if p.mio { app_de(&p.orden, &p.grupo, ident, abierta).filter(|i| f.contains_key(i)) } else { None };
        let u = uso(p);
        if let Some(k) = &k {
            let g = m.entry(k.clone()).or_default();
            (g.0, g.1) = (g.0 + p.memoria, g.1 + u.unwrap_or(0.0));
            grupos.entry(k.clone()).or_default().push((p.pid, p.inicio));
        }
        v.push(json!({"pid": p.pid, "n": p.nombre, "m": p.memoria, "c": u, "app": k}));
    }
    let nombre = |k: &str| f.get(k).map(|(_, g)| g.get("Name[es]").or_else(|| g.get("Name")).cloned().unwrap_or_default()).unwrap_or_default();
    let mut apps: Vec<Value> = m.iter().map(|(k, (b, c))| json!({"id": k, "nombre": nombre(k), "trazo": f[k].1.get("X-LibilOS-Trazo"), "m": b, "c": pasado.map(|_| c), "yo": grupos[k].iter().any(|x| x.0 == yo)})).collect();
    for x in [&mut apps, &mut v] { x.sort_by_key(|x| std::cmp::Reverse(x["m"].as_u64())) }
    let mem = lee(raiz().join("meminfo"));
    let kb = |k: &str| mem.lines().find_map(|l| l.strip_prefix(k)?.split_whitespace().next()?.parse::<u64>().ok()).unwrap_or(0) * 1024;
    let cpu = pasado.and_then(|d| Some(t.0.saturating_sub(a.as_ref()?.total.0) as f64 * 100.0 / d as f64));
    emitir(json!({"t": "procesos", "apps": apps, "v": v, "memoria": [kb("MemTotal:").saturating_sub(kb("MemAvailable:")), kb("MemTotal:")], "cpu": cpu}));
    *a = Some(Antes { hora, ticks: l.iter().map(|p| ((p.pid, p.inicio), p.ticks)).collect(), total: t, grupos });
    Ok(())
}
/// Lo medido hace mucho no sirve para comparar.
pub fn empezar() -> R {
    let mut a = ANTES.lock().unwrap_or_else(|x| x.into_inner());
    if a.as_ref().is_some_and(|x| x.hora.elapsed() > Duration::from_secs(8)) { *a = None }
    drop(a);
    publicar()
}
fn sigue(p: &(u32, u64)) -> bool {
    cuenta(&lee(raiz().join(p.0.to_string()).join("stat"))).is_some_and(|c| c.0 == p.1)
}
/// Termina una app que no responde: primero se le pide y, si sigue a los tres segundos, se corta.
pub fn forzar(id: &str) -> R {
    let l = ANTES.lock().unwrap_or_else(|x| x.into_inner()).as_ref().and_then(|a| a.grupos.get(id).cloned()).ok_or("Esa app ya se cerró.")?;
    if l.iter().any(|p| p.0 == std::process::id()) { return Err("Ajustes no se puede cerrar desde aquí.".into()) }
    let manda = |s: &str| for p in l.iter().filter(|p| sigue(p)) { let _ = salida("kill", &[s, &p.0.to_string()]); };
    manda("-TERM");
    for _ in 0..30 {
        if !l.iter().any(sigue) { break }
        std::thread::sleep(Duration::from_millis(100));
    }
    manda("-KILL");
    std::thread::sleep(Duration::from_millis(200));
    emitir(json!({"t": "forzada", "id": id, "v": !l.iter().any(sigue)}));
    publicar()
}
#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn reparte_por_app() {
        let i = |k: &str| (k == "maps").then(|| "org.libilos.Mapas.desktop".to_string());
        let a = |g: &str| (g == "run-p1-i2.scope").then(|| "org.libilos.Navegador.desktop".to_string());
        let d = |o: &str, g: &str| app_de(o, g, i, a);
        assert_eq!(d("/usr/bin/libilos-app\0/usr/share/libilos/apps/maps\0", "0::/a/run-p9-i9.scope").as_deref(), Some("org.libilos.Mapas.desktop"));
        assert_eq!(d("/usr/lib/libilos/libilos-maps-nucleo\0", "0::/a/run-p1-i2.scope").as_deref(), Some("org.libilos.Mapas.desktop"));
        assert_eq!(d("/usr/lib/webkit/WebKitWebProcess\x004\0", "0::/a/run-p1-i2.scope").as_deref(), Some("org.libilos.Navegador.desktop"));
        assert_eq!(d("/app/bin/x\0", "0::/a/app-flatpak-org.gnome.Maps-123.scope").as_deref(), Some("org.gnome.Maps.desktop"));
        // Un servicio, o la propia sesión, no es una app abierta.
        assert_eq!(d("/usr/lib/libilos/libilos-maps-nucleo\0servicio\0", "0::/a/libilos-maps.service"), None);
        assert_eq!(d("/usr/bin/libilos-shell\0", "0::/user.slice/session-1.scope"), None);
    }
    #[test]
    fn lee_la_cuenta() {
        let s = format!("7 (un (raro) x) S {} 11 22 0 0 20 0 1 0 555 9", "0 ".repeat(10).trim());
        assert_eq!(cuenta(&s), Some((555, 33)));
        assert!(cuenta("").is_none() && sigue(&(std::process::id(), cuenta(&lee("/proc/self/stat")).unwrap().0)) && !sigue(&(std::process::id(), 1)));
    }
}
