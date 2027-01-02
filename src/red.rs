//! Wi-Fi: redes cercanas, guardadas, ocultas y compartidas.
use libilos_kit::{aviso, bus::{self, *}, e, emitir, explicar, json, zbus::{blocking::Connection, zvariant::{ObjectPath, OwnedObjectPath, OwnedValue, Value as V}}, Value, R};
use std::{collections::HashMap, io::{BufRead, BufReader, Read, Write}, os::unix::net::UnixStream, thread::sleep, time::Duration};

pub const NM: &str = "org.freedesktop.NetworkManager";
pub const RUTA: &str = "/org/freedesktop/NetworkManager";
pub const UNA: &str = "org.freedesktop.NetworkManager.Settings.Connection";
pub const APARATO: &str = "org.freedesktop.NetworkManager.Device.Wireless";
const COMPARTIDA: &str = "libilos-compartir";
pub type Red = HashMap<String, Props>;

/// Pregunta al servicio del bloqueo.
pub fn clave(v: Value) -> R<Value> {
    let f = || -> std::io::Result<Value> {
        let mut s = UnixStream::connect(std::env::var("LIBILOS_CLAVE_ZOCALO").unwrap_or("/run/libilos-clave/zocalo".into()))?;
        s.set_read_timeout(Some(Duration::from_secs(25)))?;
        s.write_all(format!("{v}\n").as_bytes())?;
        let mut t = String::new();
        BufReader::new(s).read_line(&mut t)?;
        Ok(serde(&t))
    };
    f().map_err(|_| "El servicio de bloqueo no responde.".into())
}
fn serde(t: &str) -> Value {
    t.parse().unwrap_or(Value::Null)
}
pub fn aparato(c: &Connection) -> Option<String> {
    let d: Vec<OwnedObjectPath> = proxy(c, NM, RUTA, NM).ok()?.call("GetDevices", &()).ok()?;
    d.into_iter().map(|x| x.to_string()).find(|x| props(c, NM, x, "org.freedesktop.NetworkManager.Device").is_ok_and(|p| u32_(&p, "DeviceType") == 2))
}
fn bytes(p: &Props, k: &str) -> String {
    let b: Vec<u8> = p.get(k).and_then(|v| v.try_clone().ok()).and_then(|v| v.try_into().ok()).unwrap_or_default();
    String::from_utf8_lossy(&b).into_owned()
}
fn guardadas(c: &Connection) -> Vec<(String, Red)> {
    let l: Vec<OwnedObjectPath> = proxy(c, NM, "/org/freedesktop/NetworkManager/Settings", "org.freedesktop.NetworkManager.Settings").and_then(|p| p.call("ListConnections", &()).map_err(e)).unwrap_or_default();
    l.into_iter().filter_map(|p| { let s: Red = proxy(c, NM, &p, UNA).ok()?.call("GetSettings", &()).ok()?; s.contains_key("802-11-wireless").then(|| (p.to_string(), s)) }).collect()
}
fn activa(c: &Connection) -> String {
    let f = || { let w = props(c, NM, &aparato(c)?, APARATO).ok()?; let a = ruta(&w, "ActiveAccessPoint"); (a.len() > 1).then(|| props(c, NM, &a, "org.freedesktop.NetworkManager.AccessPoint").ok()).flatten().map(|p| bytes(&p, "Ssid")) };
    f().unwrap_or_default()
}
pub fn vigilar() {
    let mut antes = Value::Null;
    loop {
        if let Ok(c) = bus::sistema() {
            let g = props(&c, NM, RUTA, NM).unwrap_or_default();
            let v = json!({"wifi": si(&g, "WirelessEnabled"), "hay": aparato(&c).is_some(), "ssid": activa(&c), "conexion": u32_(&g, "Connectivity"), "compartiendo": compartiendo(&c).is_some(), "bt": libilos_kit::bt::estado(&c)});
            if v != antes {
                emitir(json!({"t": "red", "v": v}));
                antes = v;
            }
        }
        sleep(Duration::from_secs(2));
    }
}
pub fn encender(v: bool) -> R {
    bus::poner(&bus::sistema()?, NM, RUTA, NM, "WirelessEnabled", V::from(v))
}
fn seguridad(p: &Props) -> &'static str {
    let k = u32_(p, "WpaFlags") | u32_(p, "RsnFlags");
    if k & 0x200 != 0 { "empresa" } else if k & 0x100 != 0 { "psk" } else if k & 0x400 != 0 { "sae" } else if u32_(p, "Flags") & 1 != 0 { "wep" } else { "" }
}
fn publicar(c: &Connection, d: &str, buscando: bool) {
    let aps: Vec<OwnedObjectPath> = proxy(c, NM, d, APARATO).and_then(|p| p.call("GetAllAccessPoints", &()).map_err(e)).unwrap_or_default();
    let (g, ahora) = (guardadas(c), activa(c));
    let mut m: HashMap<String, (u8, &str)> = HashMap::new();
    for p in aps.iter().filter_map(|a| props(c, NM, a, "org.freedesktop.NetworkManager.AccessPoint").ok()) {
        let (n, f) = (bytes(&p, "Ssid"), p.get("Strength").and_then(|v| v.downcast_ref::<u8>().ok()).unwrap_or(0));
        if !n.is_empty() && m.get(&n).is_none_or(|x| x.0 < f) {
            m.insert(n, (f, seguridad(&p)));
        }
    }
    let mut l: Vec<Value> = m.into_iter().map(|(n, (f, s))| json!({"ssid": n, "fuerza": f, "seguridad": s, "activa": n == ahora, "ruta": g.iter().find(|x| bytes(&x.1["802-11-wireless"], "ssid") == n).map(|x| &x.0)})).collect();
    l.sort_by_key(|x| (x["activa"] != true, x["ruta"].is_null(), -x["fuerza"].as_i64().unwrap_or(0)));
    emitir(json!({"t": "redes", "v": l, "buscando": buscando}));
}
pub fn buscar() -> R {
    let c = bus::sistema()?;
    let d = aparato(&c).ok_or("No se encontró el Wi-Fi del equipo.")?;
    publicar(&c, &d, true);
    // Falla si acaba de buscar; en ese caso valen los resultados que ya tiene.
    let _ = proxy(&c, NM, &d, APARATO)?.call::<_, _, ()>("RequestScan", &(HashMap::<&str, V>::new(),));
    sleep(Duration::from_secs(4));
    publicar(&c, &d, false);
    publicar_guardadas()
}
/// Todas las que recuerda el teléfono, aunque no estén cerca. La contraseña no se incluye.
pub fn publicar_guardadas() -> R {
    let c = bus::sistema()?;
    let ahora = activa(&c);
    let mut l: Vec<Value> = guardadas(&c).into_iter().filter(|(_, s)| texto(&s["connection"], "id") != COMPARTIDA).map(|(r, s)| {
        let (n, k) = (bytes(&s["802-11-wireless"], "ssid"), s.get("802-11-wireless-security").map(|x| texto(x, "key-mgmt")).unwrap_or_default());
        let ultima = s["connection"].get("timestamp").and_then(|v| v.downcast_ref::<u64>().ok()).unwrap_or(0);
        json!({"ssid": n, "ruta": r, "seguridad": match k.as_str() { "wpa-psk" => "psk", "sae" => "sae", "wpa-eap" => "empresa", "" => "", _ => "wep" }, "auto": s["connection"].get("autoconnect").and_then(|v| v.downcast_ref::<bool>().ok()).unwrap_or(true), "oculta": si(&s["802-11-wireless"], "hidden"), "activa": n == ahora, "ultima": ultima})
    }).collect();
    l.sort_by_key(|x| (x["activa"] != true, std::cmp::Reverse(x["ultima"].as_u64())));
    emitir(json!({"t": "guardadas", "v": l}));
    Ok(())
}
pub fn ob(p: &str) -> R<ObjectPath<'static>> {
    ObjectPath::try_from(p.to_string()).map_err(e)
}
fn borrar(c: &Connection, r: &str) -> R {
    proxy(c, NM, r, UNA)?.call::<_, _, ()>("Delete", &()).map_err(e)
}
pub fn olvidar(r: &str) -> R {
    let c = bus::sistema()?;
    borrar(&c, r)?;
    sleep(Duration::from_millis(400));
    if let Some(d) = aparato(&c) {
        publicar(&c, &d, false);
    }
    publicar_guardadas()
}
/// Cambia una red guardada sin perder su contraseña: el sistema la quita al leer y hay que devolverla.
pub fn cambiar(c: &Connection, r: &str, f: impl FnOnce(&mut Red)) -> R {
    let p = proxy(c, NM, r, UNA)?;
    let mut s: Red = p.call("GetSettings", &()).map_err(e)?;
    if s.contains_key("802-11-wireless-security") {
        let k: Red = p.call("GetSecrets", &("802-11-wireless-security",)).map_err(e)?;
        for (g, v) in k {
            s.entry(g).or_default().extend(v);
        }
    }
    f(&mut s);
    p.call::<_, _, ()>("Update", &(s,)).map_err(e)
}
pub fn val(v: V<'_>) -> OwnedValue {
    v.try_into().expect("sin descriptores")
}
pub fn automatica(r: &str, v: bool) -> R {
    cambiar(&bus::sistema()?, r, |s| { s.entry("connection".into()).or_default().insert("autoconnect".into(), val(V::from(v))); })?;
    publicar_guardadas()
}
fn leer_clave(c: &Connection, r: &str) -> R<String> {
    let k: Red = proxy(c, NM, r, UNA)?.call("GetSecrets", &("802-11-wireless-security",)).map_err(|_| "No se pudo leer la contraseña.")?;
    Ok(k.get("802-11-wireless-security").map(|x| texto(x, "psk")).unwrap_or_default())
}
/// Texto de un código QR de Wi-Fi; los signos especiales llevan una barra delante.
pub fn texto_qr(ssid: &str, clave: &str, oculta: bool) -> String {
    let f = |t: &str| t.chars().flat_map(|c| ("\\;,:\"".contains(c)).then_some('\\').into_iter().chain([c])).collect::<String>();
    format!("WIFI:T:{};S:{};{}{};", if clave.is_empty() { "nopass" } else { "WPA" }, f(ssid), if clave.is_empty() { String::new() } else { format!("P:{};", f(clave)) }, if oculta { "H:true;" } else { "" })
}
pub fn qr(t: &str) -> R<Value> {
    let q = qrcodegen::QrCode::encode_text(t, qrcodegen::QrCodeEcc::Medium).map_err(|x| format!("{x:?}"))?;
    let filas: Vec<String> = (0..q.size()).map(|y| (0..q.size()).map(|x| if q.get_module(x, y) { '1' } else { '0' }).collect()).collect();
    Ok(json!(filas))
}
/// Muestra contraseña y código. Si el teléfono tiene bloqueo, antes comprueba el PIN o la contraseña.
pub fn secreto(r: &str, pin: &str) -> R {
    let q = clave(json!({"o": "estado"}))?;
    if !q["tipo"].as_str().unwrap_or_default().is_empty() {
        let p = clave(json!({"o": "probar", "clave": pin}))?;
        if p["ok"] != true {
            emitir(json!({"t": "secreto", "ok": false, "error": p["error"], "espera": p["espera"]}));
            return Ok(());
        }
    }
    let c = bus::sistema()?;
    let s: Red = proxy(&c, NM, r, UNA)?.call("GetSettings", &()).map_err(e)?;
    let (n, k) = (bytes(&s["802-11-wireless"], "ssid"), if s.contains_key("802-11-wireless-security") { leer_clave(&c, r)? } else { String::new() });
    emitir(json!({"t": "secreto", "ok": true, "ruta": r, "ssid": n, "clave": k, "qr": qr(&texto_qr(&n, &k, si(&s["802-11-wireless"], "hidden")))?}));
    Ok(())
}
pub fn conectar(n: &str, k: &str, seg: &str, oculta: bool) -> R {
    let avisa = |x: &str, m: &str| emitir(json!({"t": "conexion", "ssid": n, "estado": x, "motivo": m}));
    if seg == "empresa" || seg == "wep" {
        avisa("error", if seg == "wep" { "Esta red usa un cifrado antiguo e inseguro." } else { "Las redes con usuario todavía no se pueden configurar aquí." });
        return Ok(());
    }
    avisa("conectando", "");
    match intentar(n, k, seg, oculta) {
        Ok(()) => avisa("lista", ""),
        Err(x) => avisa("error", &explicar(&x)),
    }
    let c = bus::sistema()?;
    if let Some(d) = aparato(&c) {
        publicar(&c, &d, false);
    }
    publicar_guardadas()
}
pub fn esperar(c: &Connection, a: &str, vueltas: u32) -> bool {
    for _ in 0..vueltas {
        sleep(Duration::from_millis(500));
        match props(c, NM, a, "org.freedesktop.NetworkManager.Connection.Active").map(|p| u32_(&p, "State")) {
            Ok(2) => return true,
            Ok(0 | 1) => {}
            _ => return false,
        }
    }
    false
}
/// Enciende el Wi-Fi si estaba apagado y espera a ver la red. Devuelve la seguridad que anuncia, o nada si no está cerca.
fn acercar(c: &Connection, d: &str, n: &str, oculta: bool) -> R<Option<&'static str>> {
    let hay = || {
        let aps: Vec<OwnedObjectPath> = proxy(c, NM, d, APARATO).and_then(|p| p.call("GetAllAccessPoints", &()).map_err(e)).unwrap_or_default();
        aps.iter().filter_map(|a| props(c, NM, a, "org.freedesktop.NetworkManager.AccessPoint").ok()).find(|p| bytes(p, "Ssid") == n).map(|p| seguridad(&p))
    };
    // Una red oculta no se anuncia: basta con dar tiempo a que el Wi-Fi esté listo.
    let mut vueltas = if oculta { 2 } else { 24 };
    if !si(&props(c, NM, RUTA, NM)?, "WirelessEnabled") {
        encender(true)?;
        vueltas = vueltas.max(10);
    } else if let Some(s) = hay() {
        return Ok(Some(s));
    }
    for i in 0..vueltas {
        // Recién encendido tarda en aceptar la búsqueda; se vuelve a pedir.
        if i % 6 == 0 {
            let _ = proxy(c, NM, d, APARATO)?.call::<_, _, ()>("RequestScan", &(HashMap::<&str, V>::new(),));
        }
        sleep(Duration::from_millis(500));
        if let Some(s) = hay() {
            return Ok(Some(s));
        }
    }
    Ok(None)
}
/// Los códigos dicen «WPA» también para las redes que solo aceptan WPA3.
fn elegir<'a>(pedida: &'a str, vista: Option<&'a str>) -> &'a str {
    if (pedida, vista) == ("psk", Some("sae")) { "sae" } else { pedida }
}
fn intentar(n: &str, k: &str, seg: &str, oculta: bool) -> R {
    let c = bus::sistema()?;
    let a = aparato(&c).ok_or("No se encontró el Wi-Fi del equipo.")?;
    let vista = acercar(&c, &a, n, oculta)?;
    if vista.is_none() && !oculta {
        return Err("No se ve esa red desde aquí. Acércate e inténtalo de nuevo.".into());
    }
    let (d, seg) = (ob(&a)?, elegir(seg, vista));
    let nm = proxy(&c, NM, RUTA, NM)?;
    let previa = guardadas(&c).into_iter().find(|x| bytes(&x.1["802-11-wireless"], "ssid") == n).map(|x| x.0);
    let (a, nueva) = if let (Some(p), true) = (&previa, k.is_empty()) {
        (nm.call::<_, _, OwnedObjectPath>("ActivateConnection", &(ob(p)?, &d, ob("/")?)).map_err(e)?.to_string(), None)
    } else {
        let mut s: HashMap<&str, HashMap<&str, V>> = HashMap::from([
            ("connection", HashMap::from([("type", V::from("802-11-wireless")), ("id", V::from(n))])),
            ("802-11-wireless", HashMap::from([("ssid", V::from(n.as_bytes().to_vec())), ("hidden", V::from(oculta))])),
        ]);
        if !seg.is_empty() {
            if k.chars().count() < 8 {
                return Err("La contraseña tiene al menos 8 caracteres.".into());
            }
            s.insert("802-11-wireless-security", HashMap::from([("key-mgmt", V::from(if seg == "sae" { "sae" } else { "wpa-psk" })), ("psk", V::from(k))]));
        }
        let (n, a): (OwnedObjectPath, OwnedObjectPath) = nm.call("AddAndActivateConnection", &(s, &d, ob("/")?)).map_err(e)?;
        (a.to_string(), Some(n.to_string()))
    };
    if esperar(&c, &a, 90) {
        // La red guardada con la contraseña anterior ya no sirve.
        if let (Some(v), Some(_)) = (&previa, &nueva) {
            let _ = borrar(&c, v);
        }
        return Ok(());
    }
    // Solo se quita lo que se acaba de crear.
    if let Some(n) = &nueva {
        let _ = borrar(&c, n);
    }
    Err(if oculta { "No se encontró esa red o la contraseña no coincide." } else { "No se pudo conectar. Revisa la contraseña y la señal." }.into())
}

fn mia(c: &Connection) -> Option<(String, Red)> {
    guardadas(c).into_iter().find(|x| texto(&x.1["connection"], "id") == COMPARTIDA)
}
fn compartiendo(c: &Connection) -> Option<String> {
    let l: Vec<OwnedObjectPath> = props(c, NM, RUTA, NM).ok()?.get("ActiveConnections")?.try_clone().ok()?.try_into().ok()?;
    l.into_iter().map(|x| x.to_string()).find(|p| props(c, NM, p, "org.freedesktop.NetworkManager.Connection.Active").is_ok_and(|x| texto(&x, "Id") == COMPARTIDA))
}
/// Clave de doce letras y números, sin los que se confunden al leerlos.
fn azar() -> R<String> {
    let mut b = [0u8; 12];
    std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut b)).map_err(e)?;
    Ok(b.iter().map(|x| b"abcdefghijkmnpqrstuvwxyz23456789"[(x % 32) as usize] as char).collect())
}
pub fn compartida() -> R {
    let c = bus::sistema()?;
    let (r, s) = match mia(&c) {
        Some(x) => x,
        None => { poner_compartida("LibilOS", &azar()?)?; return Ok(()) }
    };
    let (n, k) = (bytes(&s["802-11-wireless"], "ssid"), leer_clave(&c, &r)?);
    emitir(json!({"t": "compartida", "nombre": n, "clave": k, "qr": qr(&texto_qr(&n, &k, false))?}));
    Ok(())
}
pub fn poner_compartida(n: &str, k: &str) -> R {
    if n.is_empty() || n.len() > 32 {
        return Err("El nombre debe tener entre 1 y 32 letras.".into());
    }
    if !(8..=63).contains(&k.len()) || !k.is_ascii() {
        return Err("La contraseña debe tener entre 8 y 63 letras sin acentos.".into());
    }
    let c = bus::sistema()?;
    if let Some((r, _)) = mia(&c) {
        cambiar(&c, &r, |s| {
            s.entry("802-11-wireless".into()).or_default().insert("ssid".into(), val(V::from(n.as_bytes().to_vec())));
            s.entry("802-11-wireless-security".into()).or_default().insert("psk".into(), val(V::from(k)));
        })?;
    } else {
        let s: HashMap<&str, HashMap<&str, V>> = HashMap::from([
            ("connection", HashMap::from([("type", V::from("802-11-wireless")), ("id", V::from(COMPARTIDA)), ("autoconnect", V::from(false))])),
            ("802-11-wireless", HashMap::from([("ssid", V::from(n.as_bytes().to_vec())), ("mode", V::from("ap")), ("band", V::from("bg"))])),
            ("802-11-wireless-security", HashMap::from([("key-mgmt", V::from("wpa-psk")), ("psk", V::from(k)), ("proto", V::from(vec!["rsn"])), ("pairwise", V::from(vec!["ccmp"])), ("group", V::from(vec!["ccmp"]))])),
            ("ipv4", HashMap::from([("method", V::from("shared"))])),
            ("ipv6", HashMap::from([("method", V::from("ignore"))])),
        ]);
        proxy(&c, NM, "/org/freedesktop/NetworkManager/Settings", "org.freedesktop.NetworkManager.Settings")?.call::<_, _, OwnedObjectPath>("AddConnection", &(s,)).map_err(e)?;
    }
    compartida()
}
pub fn compartir(v: bool) -> R {
    let c = bus::sistema()?;
    let nm = proxy(&c, NM, RUTA, NM)?;
    if !v {
        return compartiendo(&c).map_or(Ok(()), |a| nm.call::<_, _, ()>("DeactivateConnection", &(ob(&a)?,)).map_err(e));
    }
    let d = aparato(&c).ok_or("No se encontró el Wi-Fi del equipo.")?;
    let (r, _) = mia(&c).ok_or("Falta elegir nombre y contraseña.")?;
    let a: OwnedObjectPath = nm.call("ActivateConnection", &(ob(&r)?, ob(&d)?, ob("/")?)).map_err(e)?;
    if !esperar(&c, &a, 40) {
        aviso("Este equipo no pudo compartir su red.");
    }
    Ok(())
}
#[cfg(test)]
mod pruebas {
    #[test]
    fn wpa3_si_la_red_solo_acepta_esa() {
        assert_eq!(super::elegir("psk", Some("sae")), "sae");
        assert_eq!(super::elegir("psk", Some("psk")), "psk");
        assert_eq!(super::elegir("sae", None), "sae");
        // Una red abierta con el mismo nombre no rebaja la seguridad pedida.
        assert_eq!(super::elegir("psk", Some("")), "psk");
    }
    #[test]
    fn el_qr_protege_los_signos() {
        assert_eq!(super::texto_qr("Mi;red", "a:b\\c", false), "WIFI:T:WPA;S:Mi\\;red;P:a\\:b\\\\c;;");
        assert_eq!(super::texto_qr("Libre", "", true), "WIFI:T:nopass;S:Libre;H:true;;");
        assert!(super::qr("WIFI:T:WPA;S:a;P:12345678;;").unwrap().as_array().unwrap().len() >= 21);
    }
}
