//! Lo que el equipo dice de sí mismo. Si un dato no existe, no se inventa: se omite.
use libilos_kit::{carpeta, datos, json, leer_json, Value};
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
/// Ficha del fabricante para los modelos conocidos. Se muestra aparte de lo que se lee del equipo.
fn ficha(compatible: &str) -> Value {
    if compatible.contains("xiaomi,joyeuse") || compatible.contains("xiaomi,miatoll") || compatible.contains("xiaomi,curtana") {
        return json!({"modelo": "Redmi Note 9 Pro", "marca": "Xiaomi", "procesador": "Qualcomm Snapdragon 720G", "grafica": "Adreno 618", "pantalla": "IPS de 6.67 pulgadas, 1080 por 2400, 60 Hz", "camaras": [["Principal", "64 MP, f/1.9"], ["Gran angular", "8 MP, f/2.2, 119°"], ["Macro", "5 MP, f/2.4"], ["Profundidad", "2 MP, f/2.4"], ["Frontal", "16 MP, f/2.5"]]});
    }
    Value::Null
}
pub fn info() -> Value {
    let c = lee("/proc/device-tree/compatible").replace('\0', " ");
    let mem = lee("/proc/meminfo").lines().find_map(|l| l.strip_prefix("MemTotal:").and_then(|x| x.trim().trim_end_matches(" kB").parse::<f64>().ok())).map(|x| x * 1024.0);
    let nucleos = fs::read_dir("/sys/devices/system/cpu").into_iter().flatten().flatten().filter(|x| x.file_name().to_string_lossy().strip_prefix("cpu").is_some_and(|n| n.parse::<u32>().is_ok())).count();
    let mhz = (0..nucleos).filter_map(|i| num(format!("/sys/devices/system/cpu/cpu{i}/cpufreq/cpuinfo_max_freq"))).fold(0.0f64, f64::max) / 1000.0;
    let os = lee("/etc/os-release");
    let de = |t: &str, k: &str| t.lines().find_map(|l| l.strip_prefix(k).map(|x| x.trim_matches('"').to_string())).unwrap_or_default();
    let camaras: Vec<String> = fs::read_dir("/sys/class/video4linux").into_iter().flatten().flatten().map(|x| lee(x.path().join("name"))).filter(|n| !n.is_empty()).collect();
    let pantallas: Vec<Value> = fs::read_dir("/sys/class/drm").into_iter().flatten().flatten().filter(|x| lee(x.path().join("status")) == "connected").map(|x| json!(lee(x.path().join("modes")).lines().next().unwrap_or_default())).collect();
    let v = lee("/usr/share/libilos/version");
    json!({"version": if v.is_empty() { "0.1 en desarrollo".to_string() } else { v }, "base": de(&os, "PRETTY_NAME="), "kernel": lee("/proc/sys/kernel/osrelease"), "compilacion": lee("/proc/sys/kernel/version"), "modelo": lee("/proc/device-tree/model"), "nucleos": nucleos, "mhz": mhz, "memoria": mem, "arquitectura": std::env::consts::ARCH, "encendido": num("/proc/uptime").or_else(|| lee("/proc/uptime").split(' ').next().and_then(|x| x.parse().ok())),
        "disco": espacio("/"), "camaras": camaras, "pantallas": pantallas, "bateria": bateria(), "ficha": ficha(&c), "nombre": lee("/etc/hostname")})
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
