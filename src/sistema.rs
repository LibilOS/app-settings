//! Sonido, pantalla, hora, idioma, espacio y apps.
use crate::equipo;
use libilos_kit::{aviso, bus::{self, *}, cache, casa, datos, e, emitir, json, zbus::zvariant::Value as V, Value, R};
use std::{collections::HashMap, fs, path::{Path, PathBuf}, process::{Command, Stdio}, sync::Mutex};

pub fn salida(p: &str, a: &[&str]) -> R<String> {
    let o = Command::new(p).args(a).env("LANG", "C").output().map_err(e)?;
    if o.status.success() { Ok(String::from_utf8_lossy(&o.stdout).into_owned()) } else { Err(String::from_utf8_lossy(&o.stderr).into_owned()) }
}
pub fn sonido() -> R {
    let v = salida("pactl", &["get-sink-volume", "@DEFAULT_SINK@"]).ok().and_then(|t| t.split('%').next().and_then(|x| x.rsplit(' ').next()).and_then(|x| x.trim().parse::<i64>().ok()));
    let mut tonos = vec![];
    for d in [PathBuf::from("/usr/share/libilos/tonos"), datos().join("tonos")] {
        tonos.extend(fs::read_dir(d).into_iter().flatten().flatten().map(|x| json!([x.path(), x.path().file_stem().map(|n| n.to_string_lossy().into_owned())])));
    }
    emitir(json!({"t": "sonido", "volumen": v, "tonos": tonos}));
    Ok(())
}
pub fn volumen(v: f64) -> R {
    salida("pactl", &["set-sink-volume", "@DEFAULT_SINK@", &format!("{}%", v.clamp(0.0, 100.0).round())]).map(|_| ()).map_err(|_| "El sonido no responde.".into())
}
/// Un solo tono de muestra a la vez.
pub fn probar(tono: &str, vol: f64, vibra: bool) -> R {
    static UNO: Mutex<Option<std::process::Child>> = Mutex::new(None);
    let mut g = UNO.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(mut c) = g.take() {
        let _ = c.kill();
        let _ = c.wait();
    }
    if !tono.is_empty() {
        let p = std::env::var("LIBILOS_SONAR").unwrap_or("/usr/lib/libilos/libilos-sonar".into());
        *g = Some(Command::new(p).args([tono, &vol.round().to_string(), if vibra { "vibra" } else { "" }]).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(|_| "Los tonos no están instalados.")?);
    }
    Ok(())
}
fn luz() -> Option<PathBuf> {
    fs::read_dir("/sys/class/backlight").ok()?.flatten().next().map(|x| x.path())
}
pub fn leer_brillo() -> Option<f64> {
    let d = luz()?;
    let n = |k: &str| fs::read_to_string(d.join(k)).ok()?.trim().parse::<f64>().ok();
    Some(n("brightness")? / n("max_brightness")?.max(1.0) * 100.0)
}
pub fn brillo(v: f64) -> R {
    let d = luz().ok_or("El brillo de esta pantalla no se puede cambiar.")?;
    let m: f64 = fs::read_to_string(d.join("max_brightness")).map_err(e)?.trim().parse().map_err(e)?;
    let x = ((v.clamp(2.0, 100.0) / 100.0 * m).round() as u32).max(1);
    let c = bus::sistema()?;
    proxy(&c, "org.freedesktop.login1", "/org/freedesktop/login1/session/auto", "org.freedesktop.login1.Session")?.call::<_, _, ()>("SetBrightness", &("backlight", d.file_name().unwrap_or_default().to_string_lossy().as_ref(), x)).map_err(e)
}

const TD: [&str; 3] = ["org.freedesktop.timedate1", "/org/freedesktop/timedate1", "org.freedesktop.timedate1"];
pub fn fecha() -> R {
    let p = props(&bus::sistema()?, TD[0], TD[1], TD[2]).unwrap_or_default();
    let l = props(&bus::sistema()?, "org.freedesktop.locale1", "/org/freedesktop/locale1", "org.freedesktop.locale1").unwrap_or_default();
    let loc: Vec<String> = l.get("Locale").and_then(|v| v.try_clone().ok()).and_then(|v| v.try_into().ok()).unwrap_or_default();
    let idioma = loc.iter().find_map(|x| x.strip_prefix("LANG=")).unwrap_or_default().to_string();
    let hay: Vec<String> = salida("locale", &["-a"]).unwrap_or_default().lines().filter(|x| x.contains("utf8") && !x.starts_with("C.")).map(|x| x.replace("utf8", "UTF-8")).collect();
    emitir(json!({"t": "fecha", "zona": texto(&p, "Timezone"), "auto": si(&p, "NTP"), "puede": si(&p, "CanNTP"), "ajustada": si(&p, "NTPSynchronized"), "idioma": idioma, "idiomas": hay}));
    Ok(())
}
pub fn zonas() -> R {
    let l: Vec<String> = proxy(&bus::sistema()?, TD[0], TD[1], TD[2])?.call("ListTimezones", &()).map_err(e)?;
    emitir(json!({"t": "zonas", "v": l}));
    Ok(())
}
pub fn poner_zona(v: &str) -> R {
    proxy(&bus::sistema()?, TD[0], TD[1], TD[2])?.call::<_, _, ()>("SetTimezone", &(v, false)).map_err(e)?;
    fecha()
}
pub fn hora_auto(v: bool) -> R {
    proxy(&bus::sistema()?, TD[0], TD[1], TD[2])?.call::<_, _, ()>("SetNTP", &(v, false)).map_err(e)?;
    std::thread::sleep(std::time::Duration::from_millis(400));
    fecha()
}
pub fn hora(s: i64) -> R {
    proxy(&bus::sistema()?, TD[0], TD[1], TD[2])?.call::<_, _, ()>("SetTime", &(s * 1_000_000, false, false)).map_err(e)?;
    fecha()
}
pub fn idioma(v: &str) -> R {
    proxy(&bus::sistema()?, "org.freedesktop.locale1", "/org/freedesktop/locale1", "org.freedesktop.locale1")?.call::<_, _, ()>("SetLocale", &(vec![format!("LANG={v}")], false)).map_err(e)?;
    aviso("Se aplicará al reiniciar.");
    fecha()
}

fn mide(d: &Path) -> u64 {
    let Ok(l) = fs::read_dir(d) else { return 0 };
    l.flatten().map(|x| match x.file_type() { Ok(t) if t.is_dir() => mide(&x.path()), Ok(t) if t.is_file() => x.metadata().map_or(0, |m| m.len()), _ => 0 }).sum()
}
pub fn espacio() -> R {
    let mut v: Vec<Value> = equipo::carpetas().iter().map(|(n, d)| json!({"n": n, "b": mide(d), "ruta": d})).collect();
    v.push(json!({"n": "Datos de apps", "b": mide(&casa().join(".local/share")) + mide(&casa().join(".var"))}));
    let c = cache().parent().map(Path::to_path_buf).unwrap_or_default();
    emitir(json!({"t": "espacio", "disco": equipo::espacio(&casa().to_string_lossy()), "v": v, "temporal": mide(&c), "papelera": mide(&casa().join(".local/share/Trash"))}));
    Ok(())
}
/// Solo borra archivos temporales que las apps vuelven a crear. La papelera se vacía desde Archivos.
pub fn liberar() -> R {
    let c = cache().parent().map(Path::to_path_buf).filter(|c| *c != casa() && c.ends_with(".cache") || std::env::var_os("XDG_CACHE_HOME").is_some()).ok_or("No se encontró la carpeta temporal.")?;
    let antes = mide(&c);
    for x in fs::read_dir(&c).map_err(e)?.flatten() {
        let _ = if x.file_type().is_ok_and(|t| t.is_dir()) { fs::remove_dir_all(x.path()) } else { fs::remove_file(x.path()) };
    }
    emitir(json!({"t": "liberado", "b": antes.saturating_sub(mide(&c))}));
    espacio()
}

fn carpetas_apps() -> Vec<PathBuf> {
    let x = std::env::var("XDG_DATA_DIRS").unwrap_or("/usr/local/share:/usr/share".into());
    let propia = std::env::var("XDG_DATA_HOME").map(PathBuf::from).unwrap_or(casa().join(".local/share"));
    let mut l: Vec<PathBuf> = vec![propia.join("applications"), propia.join("flatpak/exports/share/applications"), "/var/lib/flatpak/exports/share/applications".into()];
    l.extend(x.split(':').map(|d| Path::new(d).join("applications")));
    l.dedup();
    l
}
pub fn fichas() -> HashMap<String, (PathBuf, HashMap<String, String>)> {
    let mut m = HashMap::new();
    for a in carpetas_apps().iter().filter_map(|d| fs::read_dir(d).ok()).flatten().flatten().filter(|a| a.path().extension().is_some_and(|x| x == "desktop")) {
        let t = fs::read_to_string(a.path()).unwrap_or_default();
        let g: HashMap<String, String> = t.lines().skip_while(|l| *l != "[Desktop Entry]").skip(1).take_while(|l| !l.starts_with('[')).filter_map(|l| l.split_once('=')).map(|(k, v)| (k.trim().to_string(), v.trim().to_string())).collect();
        if g.get("NoDisplay").is_some_and(|x| x == "true") || g.get("Hidden").is_some_and(|x| x == "true") {
            continue;
        }
        m.entry(a.file_name().to_string_lossy().into_owned()).or_insert((a.path(), g));
    }
    m
}
fn permisos() -> PathBuf {
    datos().join("permisos.json")
}
pub fn apps() -> R {
    let p = libilos_kit::leer_json(&permisos());
    let mut l: Vec<Value> = fichas().into_iter().map(|(id, (r, g))| {
        let s = |k: &str| g.get(k).cloned().unwrap_or_default();
        json!({"id": id, "nombre": g.get("Name[es]").cloned().unwrap_or_else(|| s("Name")), "trazo": s("X-LibilOS-Trazo"), "color": s("X-LibilOS-Color"), "propia": id.starts_with("org.libilos."), "flatpak": r.to_string_lossy().contains("flatpak"), "permisos": s("X-LibilOS-Permisos").split(';').filter(|x| !x.is_empty()).collect::<Vec<_>>(), "dados": p[&id]})
    }).collect();
    l.sort_by_key(|x| x["nombre"].as_str().unwrap_or_default().to_lowercase());
    emitir(json!({"t": "apps", "v": l}));
    Ok(())
}
pub fn app_info(id: &str) -> R {
    let f = fichas();
    let (r, _) = f.get(id).ok_or("Esa app ya no está instalada.")?;
    let mut v = json!({"id": id});
    if r.to_string_lossy().contains("flatpak") {
        let ref_ = id.trim_end_matches(".desktop");
        let t = salida("flatpak", &["info", ref_]).unwrap_or_default();
        let de = |k: &str| t.lines().find_map(|l| l.trim().strip_prefix(k).map(|x| x.trim().to_string()));
        v["version"] = json!(de("Version:"));
        v["origen"] = json!("Flathub");
        v["tamano"] = json!(de("Installed:"));
        v["datos"] = json!(mide(&casa().join(".var/app").join(ref_)));
    } else if let Ok(p) = salida("dpkg-query", &["-S", &r.to_string_lossy()]) {
        let p = p.split(':').next().unwrap_or_default().to_string();
        let t = salida("dpkg-query", &["-W", "-f=${Version}\t${Installed-Size}", &p]).unwrap_or_default();
        let (a, b) = t.split_once('\t').unwrap_or_default();
        v["paquete"] = json!(p);
        v["version"] = json!(a);
        v["tamano"] = json!(b.parse::<u64>().map(|x| x * 1024).ok());
        v["origen"] = json!(if p.starts_with("libilos") { "LibilOS" } else { "Debian" });
    }
    emitir(json!({"t": "app_info", "v": v}));
    Ok(())
}
/// Las apps propias consultan esta lista; las de Flathub además quedan limitadas por su aislamiento.
pub fn permiso(id: &str, p: &str, v: bool) -> R {
    let mut a = libilos_kit::leer_json(&permisos());
    if !a.is_object() {
        a = json!({});
    }
    a[id][p] = json!(v);
    libilos_kit::escribir(&permisos(), &a.to_string())?;
    apps()
}
pub fn energia(v: &str) -> R {
    let m = match v { "reiniciar" => "Reboot", "apagar" => "PowerOff", _ => return Err("Orden desconocida.".into()) };
    let _ = V::from(false);
    proxy(&bus::sistema()?, "org.freedesktop.login1", "/org/freedesktop/login1", "org.freedesktop.login1.Manager")?.call::<_, _, ()>(m, &(false,)).map_err(e)
}

pub fn imagenes() -> R {
    let mut l = vec![];
    let mut por_ver = vec![libilos_kit::carpeta("PICTURES", "Imágenes")];
    while let Some(d) = por_ver.pop() {
        for x in fs::read_dir(d).into_iter().flatten().flatten() {
            let (r, t) = (x.path(), x.file_type().map_err(e)?);
            if t.is_dir() && l.len() < 600 {
                por_ver.push(r);
            } else if r.extension().is_some_and(|k| ["jpg", "jpeg", "png", "webp"].contains(&k.to_string_lossy().to_lowercase().as_str())) {
                l.push((std::cmp::Reverse(x.metadata().and_then(|m| m.modified()).ok()), r));
            }
        }
    }
    l.sort();
    emitir(json!({"t": "imagenes", "v": l.into_iter().map(|x| x.1).collect::<Vec<_>>()}));
    Ok(())
}
/// El servicio trabaja aparte; mientras dura, se repite su estado cada medio segundo.
pub fn actualizar(m: &str) -> R {
    let q = "org.libilos.Paquetes";
    let p = bus::sistema().and_then(|c| proxy(&c, q, "/org/libilos/Paquetes", q));
    let pide = |m: &str| p.as_ref().ok()?.call::<_, _, String>(m, &()).ok().and_then(|t| t.parse::<Value>().ok());
    let Some(mut v) = pide("Estado") else {
        emitir(json!({"t": "actualizar", "v": {"fase": ""}, "falta": true}));
        return Ok(());
    };
    if m != "Estado" {
        p.as_ref().map_err(Clone::clone)?.call::<_, _, ()>(m, &()).map_err(e)?;
        loop {
            std::thread::sleep(std::time::Duration::from_millis(500));
            v = pide("Estado").ok_or("El servicio de actualizaciones se detuvo.")?;
            emitir(json!({"t": "actualizar", "v": v}));
            if !["buscando", "bajando", "instalando"].contains(&v["fase"].as_str().unwrap_or_default()) {
                break;
            }
        }
    }
    emitir(json!({"t": "actualizar", "v": v}));
    Ok(())
}
