//! Datos de la conexión de una red Wi-Fi y dirección IP automática o fija.
use crate::red::{aparato, cambiar, esperar, ob, val, Red, APARATO, NM, RUTA, UNA};
use libilos_kit::{bus::{self, *}, e, emitir, explicar, json, zbus::{blocking::Connection, zvariant::{OwnedObjectPath, OwnedValue, Value as V}}, Value, R};
use std::{collections::HashMap, io::ErrorKind, net::{Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream}, time::Duration};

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
fn direccion6(p: &Props, dns: Vec<String>) -> Value {
    let l: Vec<Props> = lista(p, "AddressData").into_iter().chain(lista(p, "address-data")).collect();
    let a = l.iter().find(|a| !texto(a, "address").starts_with("fe80")).cloned_props();
    json!({"ip": texto(&a, "address"), "prefijo": u32_(&a, "prefix"), "puerta": texto(p, if p.contains_key("Gateway") { "Gateway" } else { "gateway" }), "dns": dns})
}
/// Los servidores DNS en uso llegan como dieciséis bytes cada uno.
fn nombres6(p: &Props) -> Vec<String> {
    let l: Vec<Vec<u8>> = p.get("Nameservers").and_then(|v| v.try_clone().ok()).and_then(|v| v.try_into().ok()).unwrap_or_default();
    l.into_iter().filter_map(|b| <[u8; 16]>::try_from(b).ok()).map(|b| Ipv6Addr::from(b).to_string()).collect()
}
trait Copia {
    fn cloned_props(self) -> Props;
}
impl Copia for Option<&Props> {
    fn cloned_props(self) -> Props {
        self.into_iter().flatten().filter_map(|(k, v)| Some((k.clone(), v.try_clone().ok()?))).collect()
    }
}
fn conectada(c: &Connection, d: &str, r: &str) -> bool {
    props(c, NM, d, DISPOSITIVO).ok().map(|p| ruta(&p, "ActiveConnection")).filter(|a| a.len() > 1).and_then(|a| props(c, NM, &a, "org.freedesktop.NetworkManager.Connection.Active").ok()).is_some_and(|p| ruta(&p, "Connection") == r)
}
pub fn publicar(r: &str) -> R {
    let c = bus::sistema()?;
    let s: Red = proxy(&c, NM, r, UNA)?.call("GetSettings", &()).map_err(e)?;
    let vacio = Props::new();
    let g = s.get("ipv4").unwrap_or(&vacio);
    let g6 = s.get("ipv6").unwrap_or(&vacio);
    let modo6 = match texto(g6, "method").as_str() { "manual" => "manual", "disabled" | "ignore" => "no", _ => "auto" };
    let mut v = json!({"t": "ip", "proxy": libilos_kit::proxy::de(&s), "v6": {"modo": modo6, "privada": i32_(g6, "ip6-privacy") > 0, "puesta": direccion6(g6, textos(g6, "dns-data"))}, "ruta": r, "fija": texto(g, "method") == "manual", "bootp": texto(g, "method") == "manual" && libilos_kit::proxy::datos(&s).contains_key(BOOTP), "puesta": direccion(g, textos(g, "dns-data")), "activa": false});
    if let Some(d) = aparato(&c).filter(|d| conectada(&c, d, r)) {
        let (p, w) = (props(&c, NM, &d, DISPOSITIVO)?, props(&c, NM, &d, APARATO)?);
        let lee = |k: &str, i: &str| Some(ruta(&p, k)).filter(|x| x.len() > 1).and_then(|x| props(&c, NM, &x, i).ok()).unwrap_or_default();
        let (q, h) = (lee("Ip4Config", "org.freedesktop.NetworkManager.IP4Config"), lee("Ip6Config", "org.freedesktop.NetworkManager.IP6Config"));
        let ap = Some(ruta(&w, "ActiveAccessPoint")).filter(|x| x.len() > 1).and_then(|x| props(&c, NM, &x, "org.freedesktop.NetworkManager.AccessPoint").ok()).unwrap_or_default();
        v["v6"]["ahora"] = direccion6(&h, nombres6(&h));
        v["v6"]["dirs"] = json!(lista(&h, "AddressData").iter().map(|a| texto(a, "address")).collect::<Vec<_>>());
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
#[derive(Debug, PartialEq)]
pub struct Seis { ip: Ipv6Addr, prefijo: u32, puerta: Option<Ipv6Addr>, dns: Vec<Ipv6Addr> }

fn revisar6(ip: &str, prefijo: &str, puerta: &str, dns: &[String]) -> R<Seis> {
    let lee = |t: &str| t.trim().parse::<Ipv6Addr>().ok();
    let i = lee(ip).filter(|i| !i.is_loopback() && !i.is_multicast() && !i.is_unspecified() && !i.is_unicast_link_local()).ok_or("La dirección IPv6 no es válida. Ejemplo: 2001:db8::50.")?;
    let n = prefijo.trim().trim_start_matches('/').parse::<u32>().ok().filter(|n| (1..=128).contains(n)).ok_or("El prefijo va de 1 a 128. Lo más común es 64.")?;
    let p = match puerta.trim() { "" => None, t => Some(lee(t).ok_or("La puerta de enlace no es válida. Suele empezar por fe80.")?) };
    if p == Some(i) {
        return Err("La dirección IPv6 no puede ser la de la puerta de enlace.".into());
    }
    let mut d = vec![];
    for x in dns.iter().filter(|x| !x.trim().is_empty()) {
        d.push(lee(x).ok_or("Un servidor DNS no es válido. Ejemplo: 2620:fe::fe.")?);
    }
    Ok(Seis { ip: i, prefijo: n, puerta: p, dns: d })
}
fn escribir6(g: &mut HashMap<String, OwnedValue>, modo: &str, privada: bool, f: Option<&Seis>) {
    CAMPOS.iter().for_each(|k| drop(g.remove(*k)));
    let mut pon = |k: &str, v: V| drop(g.insert(k.into(), val(v)));
    pon("method", V::from(match modo { "manual" => "manual", "no" => "disabled", _ => "auto" }));
    // 2: usa una dirección temporal que cambia; 0: siempre la misma.
    pon("ip6-privacy", V::from(if privada { 2i32 } else { 0 }));
    if let Some(f) = f {
        pon("address-data", V::from(vec![HashMap::from([("address", V::from(f.ip.to_string())), ("prefix", V::from(f.prefijo))])]));
        if let Some(p) = f.puerta {
            pon("gateway", V::from(p.to_string()));
        }
        if !f.dns.is_empty() {
            pon("dns-data", V::from(f.dns.iter().map(|x| x.to_string()).collect::<Vec<_>>()));
        }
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
/// Cambia una parte de la red, se reconecta y, si no quedó bien, deja todo como estaba.
fn aplicar(r: &str, parte: &str, escribe: impl FnOnce(&mut HashMap<String, OwnedValue>), puerta: Option<Ipv4Addr>, a_mano: bool) -> R {
    let c = bus::sistema()?;
    let mut antes = None;
    cambiar(&c, r, |s| {
        let g = s.entry(parte.into()).or_default();
        antes = Some(g.iter().filter_map(|(k, v)| Some((k.clone(), v.try_clone().ok()?))).collect::<HashMap<_, _>>());
        escribe(g);
    })?;
    let Some(d) = aparato(&c).filter(|d| conectada(&c, d, r)) else { return Ok(()) };
    let mal = match reconectar(&c, &d, r) {
        Ok(true) if puerta.is_none_or(responde) => return Ok(()),
        Ok(true) => "La puerta de enlace no responde.",
        _ if a_mano => "No se pudo conectar con esa dirección. Puede que otro aparato la use.",
        _ => "No se pudo conectar.",
    };
    // Con datos que no sirven el teléfono se quedaría sin red: se vuelve a los de antes.
    let vuelve = cambiar(&c, r, |s| drop(s.insert(parte.into(), antes.unwrap_or_default()))).and_then(|_| reconectar(&c, &d, r));
    Err(format!("{mal} {}", if vuelve == Ok(true) { "La red volvió a quedar como estaba." } else { "Tampoco se pudo volver a conectar: revisa la señal." }))
}
/// Marca de que la dirección fija la dio un servidor BootP.
const BOOTP: &str = "libilos.bootp";
fn marca(s: &mut Red, k: &str, v: Option<String>) {
    let mut d = libilos_kit::proxy::datos(s);
    match v { Some(v) => drop(d.insert(k.into(), v)), None => drop(d.remove(k)) }
    if d.is_empty() { s.remove("user"); } else { s.entry("user".into()).or_default().insert("data".into(), val(V::from(d))); }
}
/// Pide la dirección con BootP y la deja puesta. Las que da BootP no caducan.
pub fn bootp(r: &str) -> R {
    let di = |x: &str, t: &str| emitir(json!({"t": "ip_paso", "estado": x, "motivo": t}));
    di("aplicando", "");
    let f = || -> R {
        let c = bus::sistema()?;
        let d = aparato(&c).filter(|d| conectada(&c, d, r)).ok_or("Conéctate primero a esta red.")?;
        let i = texto(&props(&c, NM, &d, DISPOSITIVO)?, "Interface");
        let o = std::process::Command::new(std::env::var("LIBILOS_BOOTP").unwrap_or("/usr/lib/libilos/libilos-bootp".into())).arg(i).output().map_err(e)?;
        if !o.status.success() {
            return Err(if o.status.code() == Some(2) { "Ningún servidor BootP contestó en esta red. Casi todas usan DHCP: elige Automática." } else { "No se pudo usar BootP en este teléfono." }.into());
        }
        let v: Value = std::str::from_utf8(&o.stdout).map_err(e)?.trim().parse().map_err(e)?;
        let t = |k: &str| v[k].as_str().unwrap_or_default().to_string();
        let dns: Vec<String> = v["dns"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect();
        if t("puerta").is_empty() {
            return Err("El servidor BootP no indicó la puerta de enlace, así que no habría Internet.".into());
        }
        let f = revisar(&t("ip"), &t("mascara"), &t("puerta"), &dns)?;
        aplicar(r, "ipv4", |g| escribir(g, Some(&f)), Some(f.puerta), true)?;
        cambiar(&c, r, |s| marca(s, BOOTP, Some("si".into())))
    };
    match f() {
        Ok(()) => di("lista", ""),
        Err(x) => di("error", &explicar(&x)),
    }
    publicar(r)
}
pub fn poner(r: &str, fija: bool, ip: &str, m: &str, p: &str, dns: &[String]) -> R {
    let di = |x: &str, t: &str| emitir(json!({"t": "ip_paso", "estado": x, "motivo": t}));
    di("aplicando", "");
    match (if fija { revisar(ip, m, p, dns).map(Some) } else { Ok(None) }).and_then(|f| aplicar(r, "ipv4", |g| escribir(g, f.as_ref()), f.as_ref().map(|f| f.puerta), fija)).and_then(|_| cambiar(&bus::sistema()?, r, |s| marca(s, BOOTP, None))) {
        Ok(()) => di("lista", ""),
        Err(x) => di("error", &explicar(&x)),
    }
    publicar(r)
}
pub fn poner6(r: &str, modo: &str, privada: bool, ip: &str, prefijo: &str, puerta: &str, dns: &[String]) -> R {
    let di = |x: &str, t: &str| emitir(json!({"t": "ip6_paso", "estado": x, "motivo": t}));
    di("aplicando", "");
    let f = if modo == "manual" { revisar6(ip, prefijo, puerta, dns).map(Some) } else { Ok(None) };
    match f.and_then(|f| aplicar(r, "ipv6", |g| escribir6(g, modo, privada, f.as_ref()), None, modo == "manual")) {
        Ok(()) => di("lista", ""),
        Err(x) => di("error", &explicar(&x)),
    }
    publicar(r)
}
/// El proxy no corta la conexión: se guarda con la red y, si es la que está en uso, se aplica ya.
pub fn poner_proxy(r: &str, v: &Value) -> R {
    use libilos_kit::proxy;
    let di = |x: &str, t: &str| emitir(json!({"t": "proxy_paso", "estado": x, "motivo": t}));
    let f = || -> R {
        let (v, c) = (proxy::revisar(v)?, bus::sistema()?);
        cambiar(&c, r, |s| {
            marca(s, proxy::CAMPO, (v["modo"] != "no").then(|| v.to_string()));
        })?;
        if aparato(&c).is_some_and(|d| conectada(&c, &d, r)) { proxy::aplicar(&v) } else { Ok(()) }
    };
    match f() {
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
    fn seis() {
        let r = |i: &str, n: &str, p: &str, d: &[&str]| revisar6(i, n, p, &d.iter().map(|x| x.to_string()).collect::<Vec<_>>());
        let f = r(" 2001:db8::50", "/64", "fe80::1", &["", "2620:fe::fe"]).unwrap();
        assert_eq!((f.prefijo, f.puerta.is_some(), f.dns.len()), (64, true, 1));
        for (i, n, p, d) in [("fe80::5", "64", "", ""), ("192.168.1.5", "64", "", ""), ("2001:db8::5", "0", "", ""), ("2001:db8::5", "129", "", ""), ("2001:db8::5", "64", "x", ""), ("2001:db8::5", "64", "2001:db8::5", ""), ("2001:db8::5", "64", "", "9.9.9.9")] {
            assert!(r(i, n, p, &[d]).is_err(), "{i} {n} {p} {d}");
        }
        let mut g = HashMap::from([("addresses".to_string(), val(V::from(vec![1u32]))), ("addr-gen-mode".to_string(), val(V::from(1i32)))]);
        escribir6(&mut g, "manual", false, Some(&f));
        assert_eq!(direccion6(&g, textos(&g, "dns-data")), json!({"ip": "2001:db8::50", "prefijo": 64, "puerta": "fe80::1", "dns": ["2620:fe::fe"]}));
        assert!(!g.contains_key("addresses") && g.contains_key("addr-gen-mode"));
        escribir6(&mut g, "no", true, None);
        assert_eq!((texto(&g, "method").as_str(), g.contains_key("gateway"), i32_(&g, "ip6-privacy")), ("disabled", false, 2));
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
