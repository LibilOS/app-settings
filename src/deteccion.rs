//! Lo que el kernel ve de verdad en este equipo. Un dato que no aparece se omite.
use libilos_kit::{json, Value};
use std::{fs, path::Path};

fn lee(p: impl AsRef<Path>) -> String {
    String::from_utf8_lossy(&fs::read(p).unwrap_or_default()).trim_matches(['\n', '\0', ' ']).to_string()
}
/// Entradas de una carpeta, en orden: (nombre, ruta).
fn hay(p: impl AsRef<Path>) -> Vec<(String, std::path::PathBuf)> {
    let mut l: Vec<_> = fs::read_dir(p).into_iter().flatten().flatten().map(|x| (x.file_name().to_string_lossy().into_owned(), x.path())).collect();
    l.sort();
    l
}
/// Nombre comercial del chip que se identifica como `m`.
fn chip(m: &str) -> &str {
    match m { "SM7125" => "Snapdragon 720G", _ => "" }
}
fn procesador(r: &Path) -> Option<String> {
    let m = lee(r.join("sys/devices/soc0/machine"));
    let f = lee(r.join("sys/devices/soc0/family"));
    (!m.is_empty()).then(|| if chip(&m).is_empty() { format!("{f} {m}").trim().to_string() } else { format!("{} ({m})", chip(&m)) })
}
/// Núcleos agrupados por velocidad, de más a menos: [[2, 2323.2], [6, 1804.8]].
fn nucleos(r: &Path) -> Vec<(u32, f64)> {
    let mut l: Vec<(u32, f64)> = vec![];
    for (n, p) in hay(r.join("sys/devices/system/cpu")) {
        if !n.strip_prefix("cpu").is_some_and(|x| x.parse::<u32>().is_ok()) { continue }
        let Ok(k) = lee(p.join("cpufreq/cpuinfo_max_freq")).parse::<f64>() else { continue };
        match l.iter_mut().find(|x| x.1 == k / 1000.0) { Some(x) => x.0 += 1, None => l.push((1, k / 1000.0)) }
    }
    l.sort_by(|a, b| b.1.total_cmp(&a.1));
    l
}
/// «qcom,adreno-618.0» -> «Adreno 618».
fn grafica(r: &Path) -> Option<String> {
    hay(r.join("proc/device-tree")).into_iter().filter(|x| x.0.starts_with("soc")).flat_map(|x| hay(x.1)).filter(|x| x.0.starts_with("gpu@")).find_map(|x| {
        let c = lee(x.1.join("compatible"));
        let n = c.split('\0').find_map(|y| y.strip_prefix("qcom,adreno-"))?;
        Some(format!("Adreno {}", n.split('.').next()?))
    })
}
/// Memoria instalada que declara el arranque, en bytes. Las direcciones y tamaños van en 64 bits.
fn memoria(r: &Path) -> Option<u64> {
    let s: u64 = hay(r.join("proc/device-tree")).into_iter().filter(|x| x.0.starts_with("memory@")).map(|x| {
        let b = fs::read(x.1.join("reg")).unwrap_or_default();
        b.chunks_exact(16).map(|c| u64::from_be_bytes(c[8..].try_into().unwrap_or_default())).sum::<u64>()
    }).sum();
    (s > 0).then_some(s)
}
/// El disco interno más grande: bytes y fabricante.
fn disco(r: &Path) -> Option<(u64, String)> {
    hay(r.join("sys/class/block")).into_iter().filter(|(n, p)| (n.len() == 3 && (n.starts_with("sd") || n.starts_with("vd")) || n.starts_with("mmcblk") && !n.contains('p')) && lee(p.join("removable")) != "1").filter_map(|(_, p)| {
        // El kernel cuenta siempre en bloques de 512, sea cual sea el del disco.
        Some((lee(p.join("size")).parse::<u64>().ok()? * 512, lee(p.join("device/vendor"))))
    }).max_by_key(|x| x.0)
}
/// Sensores de imagen: «s5kgw1 12-003d» -> «s5kgw1». Se descartan las piezas internas del procesador y los motores de enfoque.
fn sensores_imagen(r: &Path) -> Vec<String> {
    let mut l: Vec<String> = hay(r.join("sys/class/video4linux")).into_iter().filter(|x| x.0.starts_with("v4l-subdev")).filter_map(|x| {
        let n = lee(x.1.join("name"));
        let (a, b) = n.split_once(' ')?;
        let bus = b.split_once('-').is_some_and(|(x, y)| x.parse::<u32>().is_ok() && u32::from_str_radix(y, 16).is_ok());
        (bus && !a.starts_with("dw9")).then(|| a.to_string())
    }).collect();
    l.dedup();
    l
}
fn conexiones(r: &Path) -> Vec<String> {
    let s = r.join("sys/class");
    let mut l = vec![];
    if hay(s.join("net")).iter().any(|x| x.1.join("phy80211").exists() || x.1.join("wireless").exists()) { l.push("Wi-Fi".into()) }
    if hay(s.join("bluetooth")).iter().any(|x| x.0.starts_with("hci")) { l.push("Bluetooth".into()) }
    if hay(s.join("nfc")).iter().any(|x| x.0.starts_with("nfc")) { l.push("NFC".into()) }
    if hay(s.join("remoteproc")).iter().any(|x| lee(x.1.join("name")).contains("modem") && lee(x.1.join("state")) == "running") { l.push("Red móvil".into()) }
    l
}
/// Pantalla táctil y motor de vibración, según se presentan al sistema.
fn entradas(r: &Path) -> (String, bool, bool) {
    let l: Vec<String> = hay(r.join("sys/class/input")).into_iter().filter(|x| x.0.starts_with("input")).map(|x| lee(x.1.join("name"))).collect();
    let tactil = l.iter().find(|n| n.to_lowercase().contains("touchscreen")).map(|n| n.replace(" Touchscreen", "")).unwrap_or_default();
    (tactil, l.iter().any(|n| n.to_lowercase().contains("haptic")), l.iter().any(|n| n.contains("Headset Jack")))
}
/// (ancho, alto, Hz, ancho en mm, alto en mm) de la pantalla interna, preguntando al controlador gráfico.
fn pantalla(r: &Path) -> Option<(u32, u32, u32, u32, u32)> {
    let (n, p) = hay(r.join("sys/class/drm")).into_iter().find(|(n, p)| (n.contains("-DSI-") || n.contains("-eDP-")) && lee(p.join("status")) == "connected")?;
    let (a, b) = lee(p.join("modes")).lines().next().and_then(|m| m.split_once('x').map(|(a, b)| (a.to_string(), b.to_string())))?;
    let (w, h) = (a.parse().ok()?, b.parse().ok()?);
    let (hz, x, y) = lee(p.join("connector_id")).parse().ok().and_then(|id| conector(&r.join("dev/dri").join(n.split('-').next()?), id)).unwrap_or_default();
    Some((w, h, hz, x, y))
}
/// Hz y milímetros de un conector (DRM_IOCTL_MODE_GETCONNECTOR). Solo lee.
fn conector(tarjeta: &Path, id: u32) -> Option<(u32, u32, u32)> {
    use std::os::fd::AsRawFd;
    const MODOS: u32 = 8;
    #[repr(C)]
    #[derive(Default)]
    struct C { encoders: u64, modos: u64, props: u64, valores: u64, n_modos: u32, n_props: u32, n_encoders: u32, encoder: u32, conector: u32, tipo: u32, tipo_id: u32, conectado: u32, mm_w: u32, mm_h: u32, subpixel: u32, relleno: u32 }
    unsafe extern "C" { fn ioctl(fd: i32, orden: std::ffi::c_ulong, ...) -> i32; }
    let f = fs::File::open(tarjeta).ok()?;
    // Cada modo ocupa 68 bytes; los Hz están en el 24.
    let mut m = [0u8; 68 * MODOS as usize];
    let mut c = C { modos: m.as_mut_ptr() as u64, n_modos: MODOS, conector: id, ..Default::default() };
    // SAFETY: `c` tiene el tamaño que lleva la orden (80 bytes) y `m` sitio para los modos anunciados; ambos viven durante la llamada.
    if unsafe { ioctl(f.as_raw_fd(), 0xC050_64A7, &mut c as *mut C) } != 0 { return None }
    let hz = if c.n_modos > 0 && c.n_modos <= MODOS { u32::from_ne_bytes(m[24..28].try_into().ok()?) } else { 0 };
    Some((hz, c.mm_w, c.mm_h))
}
pub fn detecta(r: &Path) -> Value {
    let (tactil, vibra, clavija) = entradas(r);
    let modelo = lee(r.join("proc/device-tree/model"));
    json!({"modelo": modelo.split(" (").next().unwrap_or_default(), "variante": modelo.split_once('(').map(|x| x.1.trim_end_matches(')')).unwrap_or_default(),
        "procesador": procesador(r), "nucleos": nucleos(r), "grafica": grafica(r), "memoria": memoria(r), "disco": disco(r), "pantalla": pantalla(r), "tactil": tactil, "vibra": vibra, "clavija": clavija,
        "flash": hay(r.join("sys/class/leds")).iter().any(|x| x.0.contains("flash")), "imagen": sensores_imagen(r), "conexiones": conexiones(r)})
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn equipo_simulado() {
        let r = std::env::temp_dir().join(format!("libilos-deteccion-{}", std::process::id()));
        let pon = |p: &str, t: &[u8]| { let a = r.join(p); fs::create_dir_all(a.parent().unwrap()).unwrap(); fs::write(a, t).unwrap() };
        pon("proc/device-tree/model", b"Xiaomi Redmi Note 9 Pro (Global, Huaxing)\0");
        pon("proc/device-tree/soc@0/gpu@5000000/compatible", b"qcom,adreno-618.0\0qcom,adreno\0");
        pon("proc/device-tree/memory@80000000/reg", &[0x8000_0000u64, 1 << 30, 1 << 32, 1 << 32].iter().flat_map(|x| x.to_be_bytes()).collect::<Vec<_>>());
        pon("sys/devices/soc0/machine", b"SM7125\n");
        for i in 0..8 { pon(&format!("sys/devices/system/cpu/cpu{i}/cpufreq/cpuinfo_max_freq"), if i < 6 { b"1804800\n" } else { b"2323200\n" }) }
        pon("sys/class/block/sda/size", b"240959488\n"); pon("sys/class/block/sda/device/vendor", b"SKhynix \n"); pon("sys/class/block/sda1/size", b"999999999999\n");
        for (i, n) in ["msm_csiphy0", "s5kgw1 12-003d", "dw9800 12-000c", "ov16a1q 14-0010"].iter().enumerate() { pon(&format!("sys/class/video4linux/v4l-subdev{i}/name"), n.as_bytes()) }
        pon("sys/class/input/input3/name", b"Focaltech FT8756 Touchscreen\n"); pon("sys/class/nfc/nfc0/x", b"");
        pon("sys/class/drm/card0-DSI-1/status", b"connected\n"); pon("sys/class/drm/card0-DSI-1/modes", b"1080x2400\n");
        let v = detecta(&r);
        fs::remove_dir_all(&r).unwrap();
        assert_eq!((&v["modelo"], &v["variante"], &v["procesador"], &v["grafica"]), (&json!("Xiaomi Redmi Note 9 Pro"), &json!("Global, Huaxing"), &json!("Snapdragon 720G (SM7125)"), &json!("Adreno 618")));
        assert_eq!((&v["nucleos"], &v["memoria"], &v["disco"]), (&json!([[2, 2323.2], [6, 1804.8]]), &json!(5u64 << 30), &json!([123371257856u64, "SKhynix"])));
        assert_eq!((&v["imagen"], &v["tactil"], &v["conexiones"], &v["pantalla"]), (&json!(["s5kgw1", "ov16a1q"]), &json!("Focaltech FT8756"), &json!(["NFC"]), &json!([1080, 2400, 0, 0, 0])));
    }
    #[test]
    fn sin_nada_no_inventa() {
        let v = detecta(Path::new("/no-existe"));
        assert!(v["procesador"].is_null() && v["memoria"].is_null() && v["pantalla"].is_null() && v["imagen"] == json!([]));
    }
}
