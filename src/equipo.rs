//! Lo que el equipo dice de sí mismo. Si un dato no existe, no se inventa: se omite.
use libilos_kit::{bus, carpeta, datos, json, leer_json, Value};
use std::{fs, path::Path};

fn lee(p: impl AsRef<Path>) -> String {
    fs::read_to_string(p).unwrap_or_default().trim_matches(['\n', '\0', ' ']).to_string()
}
fn num(p: impl AsRef<Path>) -> Option<f64> {
    lee(p).parse().ok()
}
pub fn bateria() -> Value {
    let Some(d) = fs::read_dir("/sys/class/power_supply").ok().and_then(|l| l.flatten().map(|x| x.path()).find(|p| lee(p.join("type")) == "Battery" && num(p.join("capacity")).is_some())) else { return json!({"hay": false}) };
    let n = |k: &str| num(d.join(k));
    let (ahora, fabrica) = (n("charge_full").or(n("energy_full")), n("charge_full_design").or(n("energy_full_design")));
    let enchufe = fs::read_dir("/sys/class/power_supply").into_iter().flatten().flatten().any(|x| lee(x.path().join("type")) == "USB" && num(x.path().join("online")) == Some(1.0));
    json!({"hay": true, "nivel": n("capacity"), "estado": lee(d.join("status")), "enchufe": enchufe, "temp": n("temp").map(|x| x / 10.0), "voltaje": n("voltage_now").map(|x| x / 1e6), "corriente": n("current_now").map(|x| x / 1000.0),
        "capacidad": ahora.map(|x| x / 1000.0), "fabrica": fabrica.map(|x| x / 1000.0), "vida": ahora.zip(fabrica).filter(|x| x.1 > 0.0).map(|x| (x.0 / x.1 * 100.0).round().min(100.0)), "ciclos": n("cycle_count").filter(|x| *x > 0.0), "tecnologia": lee(d.join("technology")), "salud": lee(d.join("health")),
        "historia": leer_json(&datos().join("uso.json"))})
}
/// Cámaras que trae cada modelo conocido: nombre, sensor que la identifica y dato del fabricante. Sirve para poner nombre a lo detectado y decir qué falta.
fn camaras(compatible: &str, vistos: &[Value]) -> Value {
    if !["xiaomi,joyeuse", "xiaomi,miatoll", "xiaomi,curtana"].iter().any(|m| compatible.contains(m)) {
        return Value::Null;
    }
    json!([("Principal", "s5kgw1", "64 MP"), ("Gran angular", "", "8 MP"), ("Macro", "s5k5e9", "5 MP"), ("Profundidad", "", "2 MP"), ("Frontal", "ov16a1q", "16 MP")].map(|(n, s, d)| {
        let hay = !s.is_empty() && vistos.iter().any(|x| x == s);
        json!({"nombre": n, "hay": hay, "sensor": if hay { s.to_uppercase() } else { String::new() }, "dato": d})
    }))
}
/// Los sensores que ofrece el servicio del sistema, por su nombre común.
fn sensores() -> Vec<&'static str> {
    let s = "net.hadess.SensorProxy";
    let p = bus::sistema().and_then(|c| bus::props(&c, s, "/net/hadess/SensorProxy", s)).unwrap_or_default();
    [("HasAccelerometer", "Movimiento y giro"), ("HasAmbientLight", "luz"), ("HasProximity", "proximidad"), ("HasHeading", "brújula")].into_iter().filter(|x| bus::si(&p, x.0)).map(|x| x.1).collect()
}
pub fn info() -> Value {
    let c = std::env::var("LIBILOS_EQUIPO").map(|r| lee(Path::new(&r).join("proc/device-tree/compatible"))).unwrap_or_else(|_| lee("/proc/device-tree/compatible")).replace('\0', " ");
    let mem = lee("/proc/meminfo").lines().find_map(|l| l.strip_prefix("MemTotal:").and_then(|x| x.trim().trim_end_matches(" kB").parse::<f64>().ok())).map(|x| x * 1024.0);
    let nucleos = fs::read_dir("/sys/devices/system/cpu").into_iter().flatten().flatten().filter(|x| x.file_name().to_string_lossy().strip_prefix("cpu").is_some_and(|n| n.parse::<u32>().is_ok())).count();
    let mhz = (0..nucleos).filter_map(|i| num(format!("/sys/devices/system/cpu/cpu{i}/cpufreq/cpuinfo_max_freq"))).fold(0.0f64, f64::max) / 1000.0;
    let os = lee("/etc/os-release");
    let de = |t: &str, k: &str| t.lines().find_map(|l| l.strip_prefix(k).map(|x| x.trim_matches('"').to_string())).unwrap_or_default();
    let d = crate::deteccion::detecta(Path::new(&std::env::var("LIBILOS_EQUIPO").unwrap_or("/".into())));
    let cam = camaras(&c, d["imagen"].as_array().map_or(&[], |x| x));
    let v = lee("/usr/share/libilos/version");
    json!({"version": if v.is_empty() { "0.1 en desarrollo".to_string() } else { v }, "base": de(&os, "PRETTY_NAME="), "kernel": lee("/proc/sys/kernel/osrelease"), "compilacion": lee("/proc/sys/kernel/version"), "modelo": lee("/proc/device-tree/model"), "nucleos": nucleos, "mhz": mhz, "memoria": mem, "arquitectura": std::env::consts::ARCH, "encendido": num("/proc/uptime").or_else(|| lee("/proc/uptime").split(' ').next().and_then(|x| x.parse().ok())),
        "disco": espacio("/"), "camaras": cam, "sensores": sensores(), "bateria": bateria(), "visto": d, "nombre": lee("/etc/hostname")})
}
/// [usado, total] en bytes de la partición de esa carpeta.
pub fn espacio(r: &str) -> Value {
    let s = std::process::Command::new("df").args(["-B1", "--output=used,size", r]).output().ok().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
    let n: Vec<f64> = s.lines().nth(1).unwrap_or_default().split_whitespace().filter_map(|x| x.parse().ok()).collect();
    if n.len() == 2 { json!(n) } else { Value::Null }
}
pub fn carpetas() -> Vec<(&'static str, std::path::PathBuf)> {
    vec![("Imágenes", carpeta("PICTURES", "Imágenes")), ("Videos", carpeta("VIDEOS", "Videos")), ("Música", carpeta("MUSIC", "Música")), ("Documentos", carpeta("DOCUMENTS", "Documentos")), ("Descargas", carpeta("DOWNLOAD", "Descargas"))]
}
