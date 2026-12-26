//! SIM y red móvil. Los datos los lleva `libilos-datos`; NetworkManager no se toca porque apagaría VoLTE.
use libilos_kit::{bus::{self, *}, e, emitir, json, zbus::{blocking::Connection, zvariant::{OwnedObjectPath, Structure}}, Value, R};
use std::{collections::HashMap, io::{BufRead, BufReader, Write}, os::unix::net::UnixStream, time::Duration};
const MM: &str = "org.freedesktop.ModemManager1";
const MODEM: &str = "org.freedesktop.ModemManager1.Modem";
const SIM: &str = "org.freedesktop.ModemManager1.Sim";

pub fn servicio(v: Value) -> R<Value> {
    let f = || -> std::io::Result<Value> {
        let mut s = UnixStream::connect(std::env::var("LIBILOS_DATOS_ZOCALO").unwrap_or("/run/libilos-datos/zocalo".into()))?;
        s.set_read_timeout(Some(Duration::from_secs(3)))?;
        s.write_all(format!("{v}\n").as_bytes())?;
        let mut t = String::new();
        BufReader::new(s).read_line(&mut t)?;
        Ok(t.parse().unwrap_or(Value::Null))
    };
    let r = f().map_err(|_| "El servicio de datos móviles no responde.".to_string())?;
    if r["ok"] == true { Ok(r) } else { Err("Revisa los datos: el APN solo lleva letras, números, puntos y guiones.".into()) }
}
fn modos(p: &Props) -> Vec<u32> {
    p.get("SupportedModes").and_then(|v| v.try_clone().ok()).and_then(|v| Vec::<(u32, u32)>::try_from(v).ok()).unwrap_or_default().into_iter().map(|x| x.0).collect()
}
/// Los bits de ModemManager: 4 es 2G, 8 es 3G, 16 es 4G y 32 es 5G.
pub fn nombre_modo(m: u32) -> String {
    let l: Vec<&str> = [(32, "5G"), (16, "4G"), (8, "3G"), (4, "2G")].iter().filter(|x| m & x.0 != 0).map(|x| x.1).collect();
    match l.as_slice() { [] => "Automático".into(), [u] => format!("Solo {u}"), [a @ .., u] => format!("{} y {u}", a.join(", ")) }
}
pub fn publicar() {
    let datos = servicio(json!({"o": "estado"})).unwrap_or(Value::Null);
    let mut l = vec![];
    if let Ok(c) = bus::sistema() {
        let o = objetos(&c, MM, "/org/freedesktop/ModemManager1").unwrap_or_default();
        for (r, i) in &o {
            let Some(m) = i.get(MODEM) else { continue };
            let vacio = Props::new();
            let g = i.get("org.freedesktop.ModemManager1.Modem.Modem3gpp").unwrap_or(&vacio);
            let ruta_sim = ruta(m, "Sim");
            let s = if ruta_sim.len() > 1 { props(&c, MM, &ruta_sim, SIM).unwrap_or_default() } else { Props::new() };
            let numeros: Vec<String> = m.get("OwnNumbers").and_then(|v| v.try_clone().ok()).and_then(|v| v.try_into().ok()).unwrap_or_default();
            let intentos = m.get("UnlockRetries").and_then(|v| v.try_clone().ok()).and_then(|v| HashMap::<u32, u32>::try_from(v).ok()).unwrap_or_default();
            let actual = m.get("CurrentModes").and_then(|v| v.downcast_ref::<Structure>().ok()).and_then(|x| x.fields().first().and_then(|y| y.downcast_ref::<u32>().ok())).unwrap_or(0);
            let senal = m.get("SignalQuality").and_then(|v| v.downcast_ref::<Structure>().ok()).and_then(|x| x.fields().first().and_then(|y| y.downcast_ref::<u32>().ok())).unwrap_or(0);
            let t = u32_(m, "AccessTechnologies");
            let ranuras: Vec<OwnedObjectPath> = m.get("SimSlots").and_then(|v| v.try_clone().ok()).and_then(|v| v.try_into().ok()).unwrap_or_default();
            let operador = [texto(&s, "OperatorName"), texto(g, "OperatorName")].into_iter().find(|x| x.chars().any(char::is_alphabetic));
            l.push(json!({"ruta": r.as_str(), "sim": ruta_sim, "hay": ruta_sim.len() > 1, "operador": operador, "numero": numeros.first(), "senal": senal,
                "tec": if t & (1 << 15) != 0 { "5G" } else if t & (1 << 14) != 0 { "4G" } else if t & 0x3FE0 != 0 { "3G" } else if t & 0x1E != 0 { "2G" } else { "" },
                "registro": u32_(g, "RegistrationState"), "pide_pin": u32_(m, "UnlockRequired") == 2, "pide_puk": u32_(m, "UnlockRequired") == 4, "intentos": intentos.get(&2), "con_pin": u32_(g, "EnabledFacilityLocks") & 1 != 0,
                "modo": actual, "modo_nombre": nombre_modo(actual), "modos": modos(m).into_iter().map(|x| json!([x, nombre_modo(x)])).collect::<Vec<_>>(), "ranuras": ranuras.len(), "ranura": u32_(m, "PrimarySimSlot"), "ocupadas": ranuras.iter().filter(|x| x.len() > 1).count()}));
        }
    }
    emitir(json!({"t": "sim", "v": l, "datos": datos}));
}
pub fn pin(r: &str, que: &str, pin: &str, nuevo: &str) -> R {
    let ok = |x: &str| (4..=8).contains(&x.len()) && x.bytes().all(|b| b.is_ascii_digit());
    if !ok(pin) || (que == "cambiar" && !ok(nuevo)) {
        return Err("El PIN de la SIM tiene de 4 a 8 números.".into());
    }
    let p = proxy(&bus::sistema()?, MM, r, SIM)?;
    let x = match que {
        "entrar" => p.call::<_, _, ()>("SendPin", &(pin,)),
        "cambiar" => p.call("ChangePin", &(pin, nuevo)),
        _ => p.call("EnablePin", &(pin, que == "pedir")),
    };
    let r = x.map_err(|x| { eprintln!("{x}"); "La SIM no aceptó el PIN. Tras tres errores se bloquea y pide el código PUK de tu operador.".to_string() });
    std::thread::sleep(Duration::from_millis(600));
    publicar();
    r
}
/// `v` es el número de modo que ofrece el módem.
pub fn red(r: &str, v: &str) -> R {
    let c: Connection = bus::sistema()?;
    let (n, m) = (v.parse::<u32>().map_err(e)?, props(&c, MM, r, MODEM)?);
    let l: Vec<(u32, u32)> = m.get("SupportedModes").and_then(|v| v.try_clone().ok()).and_then(|v| v.try_into().ok()).unwrap_or_default();
    let par = l.into_iter().find(|x| x.0 == n).ok_or("Este equipo no ofrece ese tipo de red.")?;
    proxy(&c, MM, r, MODEM)?.call::<_, _, ()>("SetCurrentModes", &(par,)).map_err(e)?;
    publicar();
    Ok(())
}
#[cfg(test)]
mod pruebas {
    #[test]
    fn modos() {
        assert_eq!(super::nombre_modo(16), "Solo 4G");
        assert_eq!(super::nombre_modo(16 | 8 | 4), "4G, 3G y 2G");
    }
}
