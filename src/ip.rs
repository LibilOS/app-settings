//! Datos de la conexión de una red Wi-Fi y dirección IP automática o fija.
use crate::red::{aparato, cambiar, esperar, ob, val, Red, APARATO, NM, RUTA, UNA};
use libilos_kit::{bus::{self, *}, e, emitir, explicar, json, zbus::{blocking::Connection, zvariant::{OwnedObjectPath, OwnedValue, Value as V}}, Value, R};
use std::{collections::HashMap, io::ErrorKind, net::{Ipv4Addr, SocketAddr, TcpStream}, time::Duration};

const DISPOSITIVO: &str = "org.freedesktop.NetworkManager.Device";
/// Lo que se quita al cambiar de modo. «addresses» y «dns» son las formas antiguas de lo mismo.
const CAMPOS: [&str; 7] = ["address-data", "addresses", "gateway", "dns-data", "dns", "ignore-auto-dns", "may-fail"];

fn lista(p: &Props, k: &str) -> Vec<Props> {
    p.get(k).and_then(|v| v.try_clone().ok()).and_then(|v| v.try_into().ok()).unwrap_or_default()
}
fn textos(p: &Props, k: &str) -> Vec<String> {
    p.get(k).and_then(|v| v.try_clone().ok()).and_then(|v| v.try_into().ok()).unwrap_or_default()
}
fn mascara(n: u32) -> Ipv4Addr {
    Ipv4Addr::from(u32::MAX.checked_shl(32 - n.min(32)).unwrap_or(0))
}
/// La primera dirección de una configuración, con su máscara, su puerta y sus DNS.
fn direccion(p: &Props, dns: Vec<String>) -> Value {
    let a = lista(p, "AddressData").into_iter().chain(lista(p, "address-data")).next().unwrap_or_default();
    let ip = texto(&a, "address");
    let m = if ip.is_empty() { String::new() } else { mascara(u32_(&a, "prefix")).to_string() };
    json!({"ip": ip, "mascara": m, "puerta": texto(p, if p.contains_key("Gateway") { "Gateway" } else { "gateway" }), "dns": dns})
}
fn conectada(c: &Connection, d: &str, r: &str) -> bool {
    props(c, NM, d, DISPOSITIVO).ok().map(|p| ruta(&p, "ActiveConnection")).filter(|a| a.len() > 1).and_then(|a| props(c, NM, &a, "org.freedesktop.NetworkManager.Connection.Active").ok()).is_some_and(|p| ruta(&p, "Connection") == r)
}
pub fn publicar(r: &str) -> R {
    let c = bus::sistema()?;
    let s: Red = proxy(&c, NM, r, UNA)?.call("GetSettings", &()).map_err(e)?;
    let vacio = Props::new();
    let g = s.get("ipv4").unwrap_or(&vacio);
    let mut v = json!({"t": "ip", "ruta": r, "fija": texto(g, "method") == "manual", "puesta": direccion(g, textos(g, "dns-data")), "activa": false});
    if let Some(d) = aparato(&c).filter(|d| conectada(&c, d, r)) {
        let (p, w) = (props(&c, NM, &d, DISPOSITIVO)?, props(&c, NM, &d, APARATO)?);
        let lee = |k: &str, i: &str| Some(ruta(&p, k)).filter(|x| x.len() > 1).and_then(|x| props(&c, NM, &x, i).ok()).unwrap_or_default();
        let (q, h) = (lee("Ip4Config", "org.freedesktop.NetworkManager.IP4Config"), lee("Ip6Config", "org.freedesktop.NetworkManager.IP6Config"));
        let ap = Some(ruta(&w, "ActiveAccessPoint")).filter(|x| x.len() > 1).and_then(|x| props(&c, NM, &x, "org.freedesktop.NetworkManager.AccessPoint").ok()).unwrap_or_default();
        // Las que empiezan por fe80 solo sirven dentro de la red.
        let seis = lista(&h, "AddressData").iter().map(|a| texto(a, "address")).find(|a| !a.starts_with("fe80")).unwrap_or_default();
        v["activa"] = json!(true);
        v["ahora"] = direccion(&q, lista(&q, "NameserverData").iter().map(|a| texto(a, "address")).collect());
        v["seis"] = json!(seis);
        v["mac"] = json!(texto(&w, "HwAddress"));
        v["velocidad"] = json!(u32_(&w, "Bitrate") / 1000);
        v["frecuencia"] = json!(u32_(&ap, "Frequency"));
        v["senal"] = json!(ap.get("Strength").and_then(|x| x.downcast_ref::<u8>().ok()));
    }
    emitir(v);
    Ok(())
}
#[derive(Debug, PartialEq)]
pub struct Fija { ip: Ipv4Addr, prefijo: u32, puerta: Ipv4Addr, dns: Vec<Ipv4Addr> }

fn leer_ip(t: &str) -> Option<Ipv4Addr> {
    t.trim().replace(',', ".").parse().ok()
}
/// Revisa los datos antes de tocar nada. La máscara puede ser «255.255.255.0» o «24».
fn revisar(ip: &str, mascara_: &str, puerta: &str, dns: &[String]) -> R<Fija> {
    let i = leer_ip(ip).filter(|i| !i.is_loopback() && !i.is_multicast() && !i.is_unspecified() && !i.is_broadcast()).ok_or("La dirección IP no es válida. Ejemplo: 192.168.1.50.")?;
    let t = mascara_.trim().trim_start_matches('/');
    let n = t.parse::<u32>().ok().or_else(|| leer_ip(t).map(u32::from).filter(|m| m.leading_ones() + m.trailing_zeros() == 32).map(u32::leading_ones)).filter(|n| (8..=30).contains(n)).ok_or("La máscara no es válida. La más común es 255.255.255.0.")?;
    let p = leer_ip(puerta).ok_or("La puerta de enlace no es válida. Suele ser la dirección del módem.")?;
    let (m, a, b) = (u32::from(mascara(n)), u32::from(i), u32::from(p));
    if a & m != b & m {
        return Err("La dirección IP y la puerta de enlace no son de la misma red.".into());
    }
    if a == b {
        return Err("La dirección IP no puede ser la de la puerta de enlace.".into());
    }
    if [a, b].iter().any(|x| x & !m == 0 || x & !m == !m) {
        return Err("La primera y la última dirección de la red están reservadas.".into());
    }
    let mut d = vec![];
    for x in dns.iter().filter(|x| !x.trim().is_empty()) {
        d.push(leer_ip(x).ok_or("Un servidor DNS no es válido. Ejemplo: 9.9.9.9.")?);
    }
    // Casi todos los módems responden también como DNS.
    Ok(Fija { ip: i, prefijo: n, puerta: p, dns: if d.is_empty() { vec![p] } else { d } })
}
fn escribir(g: &mut HashMap<String, OwnedValue>, f: Option<&Fija>) {
    CAMPOS.iter().for_each(|k| drop(g.remove(*k)));
    let mut pon = |k: &str, v: V| drop(g.insert(k.into(), val(v)));
    pon("method", V::from(if f.is_some() { "manual" } else { "auto" }));
    if let Some(f) = f {
        pon("address-data", V::from(vec![HashMap::from([("address", V::from(f.ip.to_string())), ("prefix", V::from(f.prefijo))])]));
        pon("gateway", V::from(f.puerta.to_string()));
        pon("dns-data", V::from(f.dns.iter().map(|x| x.to_string()).collect::<Vec<_>>()));
    }
}
/// Falso solo si nadie contesta en esa dirección. Rechazar la conexión también es contestar.
fn responde(p: Ipv4Addr) -> bool {
    if let Some(x) = std::env::var("LIBILOS_PUERTA").ok().filter(|_| cfg!(debug_assertions)) {
        return x != p.to_string();
    }
    !TcpStream::connect_timeout(&SocketAddr::from((p, 53)), Duration::from_secs(5)).is_err_and(|x| matches!(x.kind(), ErrorKind::HostUnreachable | ErrorKind::NetworkUnreachable))
}
fn reconectar(c: &Connection, d: &str, r: &str) -> R<bool> {
    let a: OwnedObjectPath = proxy(c, NM, RUTA, NM)?.call("ActivateConnection", &(ob(r)?, ob(d)?, ob("/")?)).map_err(e)?;
    Ok(esperar(c, &a, 60))
}
fn aplicar(r: &str, f: Option<Fija>) -> R {
    let c = bus::sistema()?;
    let mut antes = None;
    cambiar(&c, r, |s| {
        let g = s.entry("ipv4".into()).or_default();
        antes = Some(g.iter().filter_map(|(k, v)| Some((k.clone(), v.try_clone().ok()?))).collect::<HashMap<_, _>>());
        escribir(g, f.as_ref());
    })?;
    let Some(d) = aparato(&c).filter(|d| conectada(&c, d, r)) else { return Ok(()) };
    let mal = match reconectar(&c, &d, r) {
        Ok(true) if f.as_ref().is_none_or(|f| responde(f.puerta)) => return Ok(()),
        Ok(true) => "La puerta de enlace no responde.",
        _ if f.is_some() => "No se pudo conectar con esa dirección. Puede que otro aparato la use.",
        _ => "No se pudo conectar.",
    };
    // Con datos que no sirven el teléfono se quedaría sin red: se vuelve a los de antes.
    let vuelve = cambiar(&c, r, |s| drop(s.insert("ipv4".into(), antes.unwrap_or_default()))).and_then(|_| reconectar(&c, &d, r));
    Err(format!("{mal} {}", if vuelve == Ok(true) { "La red volvió a quedar como estaba." } else { "Tampoco se pudo volver a conectar: revisa la señal." }))
}
pub fn poner(r: &str, fija: bool, ip: &str, m: &str, p: &str, dns: &[String]) -> R {
    let di = |x: &str, t: &str| emitir(json!({"t": "ip_paso", "estado": x, "motivo": t}));
    di("aplicando", "");
    match (if fija { revisar(ip, m, p, dns).map(Some) } else { Ok(None) }).and_then(|f| aplicar(r, f)) {
        Ok(()) => di("lista", ""),
        Err(x) => di("error", &explicar(&x)),
    }
    publicar(r)
}
#[cfg(test)]
mod pruebas {
    use super::*;
    fn r(i: &str, m: &str, p: &str, d: &[&str]) -> R<Fija> {
        revisar(i, m, p, &d.iter().map(|x| x.to_string()).collect::<Vec<_>>())
    }
    #[test]
    fn acepta_lo_correcto() {
        let f = r(" 192.168.1.50", "255.255.255.0", "192.168.1.1", &["", "9.9.9.9"]).unwrap();
        assert_eq!((f.prefijo, f.dns), (24, vec![Ipv4Addr::new(9, 9, 9, 9)]));
        assert_eq!(r("10,0,3,7", "/22", "10.0.0.1", &[]).unwrap().dns, vec![Ipv4Addr::new(10, 0, 0, 1)]);
    }
    #[test]
    fn rechaza_lo_que_deja_sin_red() {
        for (i, m, p, d) in [("192.168.1", "24", "192.168.1.1", ""), ("127.0.0.5", "24", "127.0.0.1", ""), ("192.168.1.5", "255.0.255.0", "192.168.1.1", ""), ("192.168.1.5", "32", "192.168.1.1", ""), ("192.168.1.5", "24", "192.168.2.1", ""), ("192.168.1.1", "24", "192.168.1.1", ""), ("192.168.1.255", "24", "192.168.1.1", ""), ("192.168.1.0", "24", "192.168.1.1", ""), ("192.168.1.5", "24", "192.168.1.1", "nueve")] {
            assert!(r(i, m, p, &[d]).is_err(), "{i} {m} {p} {d}");
        }
    }
    #[test]
    fn cambia_de_modo_sin_restos() {
        let mut g = HashMap::from([("addresses".to_string(), val(V::from(vec![1u32]))), ("dns".to_string(), val(V::from(vec![1u32]))), ("route-metric".to_string(), val(V::from(5i64)))]);
        escribir(&mut g, Some(&r("192.168.1.50", "24", "192.168.1.1", &[]).unwrap()));
        assert!(!g.contains_key("addresses") && !g.contains_key("dns") && g.contains_key("route-metric"));
        assert_eq!(direccion(&g, textos(&g, "dns-data")), json!({"ip": "192.168.1.50", "mascara": "255.255.255.0", "puerta": "192.168.1.1", "dns": ["192.168.1.1"]}));
        escribir(&mut g, None);
        assert_eq!((texto(&g, "method").as_str(), g.len()), ("auto", 2));
    }
}
