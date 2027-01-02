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
const TRESGPP: &str = "org.freedesktop.ModemManager1.Modem.Modem3gpp";
const PORTADOR: &str = "org.freedesktop.ModemManager1.Bearer";

fn pares(p: &Props) -> Vec<(u32, u32)> {
    p.get("SupportedModes").and_then(|v| v.try_clone().ok()).and_then(|v| v.try_into().ok()).unwrap_or_default()
}
/// El módem repite cada combinación con distinta preferida: se ofrece una vez, de la más completa a la más corta.
fn modos(p: &[(u32, u32)]) -> Vec<u32> {
    let mut l: Vec<u32> = p.iter().map(|x| x.0).collect();
    l.sort_by_key(|x| std::cmp::Reverse((x.count_ones(), *x)));
    l.dedup();
    l
}
/// De las que permiten lo mismo, la que prefiere la red más nueva.
fn mejor(p: &[(u32, u32)], n: u32) -> Option<(u32, u32)> {
    p.iter().copied().filter(|x| x.0 == n).max_by_key(|x| x.1)
}
fn dic(p: &Props, k: &str) -> Props {
    p.get(k).and_then(|v| v.try_clone().ok()).and_then(|v| Props::try_from(v).ok()).unwrap_or_default()
}
/// Las conexiones abiertas del módem: la de Internet y la de las llamadas por 4G.
fn portadores(c: &Connection, m: &Props) -> (Value, bool) {
    let l: Vec<OwnedObjectPath> = m.get("Bearers").and_then(|v| v.try_clone().ok()).and_then(|v| v.try_into().ok()).unwrap_or_default();
    let (mut datos, mut volte) = (Value::Null, false);
    for p in l.iter().filter_map(|r| props(c, MM, r, PORTADOR).ok()).filter(|p| si(p, "Connected")) {
        let apn = texto(&dic(&p, "Properties"), "apn");
        if apn.eq_ignore_ascii_case("ims") {
            volte = true;
        } else {
            datos = json!({"apn": apn, "ip": texto(&dic(&p, "Ip4Config"), "address")});
        }
    }
    (datos, volte)
}
/// Los bits de ModemManager: 2 es 2G, 4 es 3G, 8 es 4G y 16 es 5G.
pub fn nombre_modo(m: u32) -> String {
    let l: Vec<&str> = [(16, "5G"), (8, "4G (LTE)"), (4, "3G"), (2, "2G")].iter().filter(|x| m & x.0 != 0).map(|x| x.1).collect();
    match l.as_slice() { [] => "Automático".into(), [u] => format!("Solo {u}"), [a @ .., u] => format!("{} y {u}", a.join(", ")) }
}
/// Dónde está la tarjeta que se usa: (ranura, identificador) de las ocupadas. El módem de este teléfono dice «2» con la
/// tarjeta en la primera y la describe con dos objetos distintos; por eso se comparan los identificadores.
fn en_uso(ocupadas: &[(u32, String)], id: &str, dice: u32) -> u32 {
    match ocupadas {
        [una] => una.0,
        l => l.iter().find(|x| !id.is_empty() && x.1 == id).map_or(dice, |x| x.0),
    }
}
/// Firmware e IMEI del módem, para Información.
pub fn firmware() -> (Value, Value) {
    let m = bus::sistema().and_then(|c| objetos(&c, MM, "/org/freedesktop/ModemManager1")).unwrap_or_default().into_iter().find_map(|(_, i)| i.get(MODEM).map(|m| (texto(m, "Revision").split_whitespace().next().unwrap_or_default().to_string(), texto(m, "EquipmentIdentifier"))));
    m.map_or((Value::Null, Value::Null), |x| (json!(x.0), json!(x.1)))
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
            let ocupadas: Vec<(u32, String)> = ranuras.iter().enumerate().filter(|x| x.1.len() > 1).map(|(n, x)| (n as u32 + 1, props(&c, MM, x, SIM).map(|p| texto(&p, "SimIdentifier")).unwrap_or_default())).collect();
            let (conexion, volte) = portadores(&c, m);
            l.push(json!({"conexion": conexion, "volte": volte, "red": Some(texto(g, "OperatorName")).filter(|x| x.chars().any(char::is_alphabetic)), "codigo": texto(g, "OperatorCode"), "ruta": r.as_str(), "sim": ruta_sim, "hay": ruta_sim.len() > 1, "operador": operador, "numero": numeros.first(), "tarjeta": texto(&s, "SimIdentifier"), "imei": texto(m, "EquipmentIdentifier"), "firmware": texto(m, "Revision").split_whitespace().next(), "senal": senal,
                "tec": if t & (1 << 15) != 0 { "5G" } else if t & (1 << 14) != 0 { "4G" } else if t & 0x3FE0 != 0 { "3G" } else if t & 0x1E != 0 { "2G" } else { "" },
                "registro": u32_(g, "RegistrationState"), "pide_pin": u32_(m, "UnlockRequired") == 2, "pide_puk": u32_(m, "UnlockRequired") == 4, "intentos": intentos.get(&2), "con_pin": u32_(g, "EnabledFacilityLocks") & 1 != 0,
                "modo": actual, "modo_nombre": nombre_modo(actual), "modos": modos(&pares(m)).into_iter().map(|x| json!([x, nombre_modo(x)])).collect::<Vec<_>>(), "ranuras": ranuras.len(), "ranura": en_uso(&ocupadas, &texto(&s, "SimIdentifier"), u32_(m, "PrimarySimSlot")), "ocupadas": ocupadas.iter().map(|x| x.0).collect::<Vec<_>>()}));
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
    let par = mejor(&pares(&m), n).ok_or("Este equipo no ofrece ese tipo de red.")?;
    proxy(&c, MM, r, MODEM)?.call::<_, _, ()>("SetCurrentModes", &(par,)).map_err(e)?;
    publicar();
    Ok(())
}
fn sin_llamadas(c: &Connection, r: &str) -> R {
    let l: Vec<OwnedObjectPath> = proxy(c, MM, r, "org.freedesktop.ModemManager1.Modem.Voice")?.call("ListCalls", &()).unwrap_or_default();
    let viva = |x: &OwnedObjectPath| props(c, MM, x, "org.freedesktop.ModemManager1.Call").is_ok_and(|p| !matches!(i32_(&p, "State"), 0 | 7));
    if l.iter().any(viva) { Err("Termina la llamada antes de cambiar esto.".into()) } else { Ok(()) }
}
/// Redes de operadores al alcance. Tarda uno o dos minutos y mientras tanto el módem atiende menos.
pub fn buscar(r: &str) -> R {
    let di = |x: &str, v: Value, m: &str| emitir(json!({"t": "operadores", "estado": x, "v": v, "motivo": m}));
    di("buscando", json!([]), "");
    let f = || -> R<Value> {
        let c = bus::sistema()?;
        sin_llamadas(&c, r)?;
        let l: Vec<Props> = proxy(&c, MM, r, TRESGPP)?.call("Scan", &()).map_err(|x| { eprintln!("{x}"); "No se pudo buscar. Inténtalo de nuevo en un momento.".to_string() })?;
        Ok(json!(juntar(l.iter().map(|p| (texto(p, "operator-code"), [texto(p, "operator-long"), texto(p, "operator-short")].into_iter().find(|x| !x.is_empty()).unwrap_or_default(), u32_(p, "status"), u32_(p, "access-technology"))).collect())))
    };
    match f() {
        Ok(v) => di("lista", v, ""),
        Err(x) => di("error", json!([]), &x),
    }
    Ok(())
}
/// Una fila por operador: la misma red aparece una vez por cada tecnología.
fn juntar(l: Vec<(String, String, u32, u32)>) -> Vec<Value> {
    let mut m: Vec<(String, String, u32, u32)> = vec![];
    for (c, n, e, t) in l.into_iter().filter(|x| !x.0.is_empty()) {
        match m.iter_mut().find(|x| x.0 == c) {
            Some(x) => { x.3 |= t; if e == 2 || (e == 1 && x.2 != 2) { x.2 = e } if x.1.is_empty() { x.1 = n } }
            None => m.push((c, n, e, t)),
        }
    }
    // La actual primero y las que no admiten esta SIM al final.
    m.sort_by_key(|x| (match x.2 { 2 => 0, 3 => 2, _ => 1 }, x.1.clone()));
    m.into_iter().map(|(c, n, e, t)| {
        let tec: Vec<&str> = [(1 << 14, "4G"), (0x3FE0, "3G"), (0x1E, "2G")].iter().filter(|x| t & x.0 != 0).map(|x| x.1).collect();
        json!({"codigo": c, "nombre": if n.is_empty() { &c } else { &n }, "actual": e == 2, "prohibida": e == 3, "tec": tec.join(", ")})
    }).collect()
}
/// Con el código vacío, el teléfono elige la red. Si la elegida no lo acepta, vuelve a ese modo.
pub fn registrar(r: &str, codigo: &str) -> R {
    let di = |x: &str, m: &str| emitir(json!({"t": "registro", "estado": x, "codigo": codigo, "motivo": m}));
    if codigo.len() > 6 || !codigo.bytes().all(|b| b.is_ascii_digit()) {
        return Err("Esa red no es válida.".into());
    }
    di("aplicando", "");
    let f = || -> R {
        let c = bus::sistema()?;
        sin_llamadas(&c, r)?;
        let p = proxy(&c, MM, r, TRESGPP)?;
        let mut bien = p.call::<_, _, ()>("Register", &(codigo,)).map_err(|x| eprintln!("{x}")).is_ok();
        if bien {
            bien = (0..60).any(|i| {
                if i > 0 { std::thread::sleep(Duration::from_millis(500)) }
                props(&c, MM, r, TRESGPP).is_ok_and(|p| matches!(u32_(&p, "RegistrationState"), 1 | 5 | 6 | 7 | 9 | 10) && (codigo.is_empty() || texto(&p, "OperatorCode") == codigo))
            });
        }
        if bien {
            return Ok(());
        }
        if codigo.is_empty() {
            return Err("Todavía no hay señal. El teléfono seguirá buscando red por su cuenta.".into());
        }
        let _ = p.call::<_, _, ()>("Register", &("",));
        Err("Esa red no aceptó tu SIM. El teléfono volvió a elegir la red por su cuenta.".into())
    };
    match f() {
        Ok(()) => di("lista", ""),
        Err(x) => di("error", &x),
    }
    publicar();
    Ok(())
}
const VOZ: &str = "org.freedesktop.ModemManager1.Modem.Voice";
const USSD: &str = "org.freedesktop.ModemManager1.Modem.Modem3gpp.Ussd";
/// Llamada en espera. La guarda la red del operador: se pregunta cada vez.
pub fn espera(r: &str, v: Option<bool>) -> R {
    let f = || -> R<bool> {
        let c = bus::sistema()?;
        if let Some(v) = v {
            sin_llamadas(&c, r)?;
            proxy(&c, MM, r, VOZ)?.call::<_, _, ()>("CallWaitingSetup", &(v,)).map_err(|x| { eprintln!("{x}"); "Tu operador no aceptó el cambio.".to_string() })?;
        }
        proxy(&c, MM, r, VOZ)?.call("CallWaitingQuery", &()).map_err(e)
    };
    let x = f();
    if let (Some(_), Err(m)) = (v, &x) {
        libilos_kit::aviso(&libilos_kit::explicar(m));
    }
    emitir(json!({"t": "espera", "v": {"ruta": r, "hay": x.is_ok() || v.is_some(), "v": x.unwrap_or(false)}}));
    Ok(())
}
/// Un código del operador (*133#) o la respuesta a lo que preguntó. Vacío cierra la conversación.
pub fn codigo(r: &str, t: &str) -> R {
    let di = |x: &str, v: &str, sigue: bool| emitir(json!({"t": "ussd", "v": {"estado": x, "texto": v, "sigue": sigue}}));
    let c = bus::sistema()?;
    let p = proxy(&c, MM, r, USSD)?;
    if t.is_empty() {
        let _ = p.call::<_, _, ()>("Cancel", &());
        di("", "", false);
        return Ok(());
    }
    if t.len() > 160 {
        return Err("Ese código es demasiado largo.".into());
    }
    di("enviando", "", false);
    // 3: el operador espera una respuesta.
    let sigue = || props(&c, MM, r, USSD).is_ok_and(|p| u32_(&p, "State") == 3);
    let x: Result<String, _> = if sigue() {
        p.call("Respond", &(t,))
    } else {
        sin_llamadas(&c, r)?;
        p.call("Initiate", &(t,))
    };
    match x {
        Ok(v) => di("lista", v.trim(), sigue()),
        Err(x) => {
            eprintln!("{x}");
            let _ = p.call::<_, _, ()>("Cancel", &());
            di("error", "El operador no respondió a ese código. Comprueba que esté bien escrito; algunos no funcionan en 4G.", false);
        }
    }
    Ok(())
}
/// Cambia de tarjeta. El módem se reinicia y tarda en volver.
pub fn ranura(r: &str, n: u32) -> R {
    let c = bus::sistema()?;
    sin_llamadas(&c, r)?;
    proxy(&c, MM, r, MODEM)?.call::<_, _, ()>("SetPrimarySimSlot", &(n,)).map_err(|x| { eprintln!("{x}"); "El módem no aceptó el cambio de SIM.".to_string() })?;
    publicar();
    Ok(())
}
#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn cada_modo_una_vez() {
        // Lo que anuncia el módem del Redmi Note 9 Pro.
        let p = [(2, 0), (4, 0), (8, 0), (6, 4), (6, 2), (10, 8), (10, 2), (12, 8), (12, 4), (14, 8), (14, 4), (14, 2)];
        assert_eq!(modos(&p), [14, 12, 10, 6, 8, 4, 2]);
        assert_eq!((mejor(&p, 14), mejor(&p, 8), mejor(&p, 16)), (Some((14, 8)), Some((8, 0)), None));
    }
    #[test]
    fn la_ranura_es_la_de_la_tarjeta() {
        let l = [(1, "89a".to_string()), (2, "89b".to_string())];
        assert_eq!((en_uso(&l[..1], "", 2), en_uso(&l, "89a", 2), en_uso(&l, "89b", 1), en_uso(&l, "", 2), en_uso(&[], "", 1)), (1, 1, 2, 2, 1));
    }
    #[test]
    fn una_fila_por_operador() {
        let f = |c: &str, n: &str, e, t| (c.to_string(), n.to_string(), e, t);
        let l = juntar(vec![f("334020", "TELCEL", 3, 1 << 14), f("334140", "", 1, 1 << 5), f("334140", "BAIT", 2, 1 << 14), f("", "x", 1, 0), f("334050", "", 1, 2)]);
        assert_eq!(l.iter().map(|x| x["nombre"].as_str().unwrap()).collect::<Vec<_>>(), ["BAIT", "334050", "TELCEL"]);
        assert_eq!((&l[0]["tec"], &l[0]["actual"], &l[2]["prohibida"]), (&json!("4G, 3G"), &json!(true), &json!(true)));
    }
    #[test]
    fn nombres() {
        assert_eq!(super::nombre_modo(8), "Solo 4G (LTE)");
        assert_eq!(super::nombre_modo(14), "4G (LTE), 3G y 2G");
        assert_eq!(super::nombre_modo(16 | 8), "5G y 4G (LTE)");
    }
}
