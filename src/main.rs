//! Núcleo de Ajustes. Cada módulo atiende una parte del sistema; aquí solo se reparten las órdenes.
mod android;
mod copias;
mod deteccion;
mod equipo;
mod fuentes;
mod ip;
mod procesos;
mod red;
mod sim;
mod sistema;
mod usb;
use libilos_kit::bt;
use libilos_kit::{aviso, config, emitir, escribir, explicar, hilo, json, leer_json, servir, Value, R};
use std::sync::mpsc::{channel, Sender};
use std::thread::JoinHandle;

/// Guarda solo lo que cambió: la Shell y otras apps escriben en el mismo archivo.
pub fn preferencia(v: &Value) -> R {
    let r = config().join("shell.json");
    let mut a = leer_json(&r);
    if !a.is_object() {
        a = json!({});
    }
    for (k, x) in v.as_object().into_iter().flatten() {
        a[k] = x.clone();
    }
    escribir(&r, &a.to_string())
}
pub fn preferencias() -> Value {
    leer_json(&config().join("shell.json"))
}
/// Lo que tarda (redes, medir carpetas) va aparte para no detener lo demás.
fn aparte(f: impl FnOnce() -> R + Send + 'static) -> R {
    hilo(move || {
        if let Err(x) = f() {
            eprintln!("{x}");
            aviso(&explicar(&x));
        }
    });
    Ok(())
}

/// Lo que habla con servicios del sistema va en filas propias: si uno tarda o no existe, no detiene a los
/// demás ni al guardado de preferencias. Dentro de cada fila se respeta el orden.
struct Filas([Option<Sender<Trabajo>>; 4], Vec<JoinHandle<()>>);
type Trabajo = Box<dyn FnOnce() -> R + Send>;
impl Filas {
    fn nuevas() -> Self {
        let mut h = vec![];
        let t = std::array::from_fn(|_| {
            let (t, r) = channel::<Trabajo>();
            h.push(std::thread::spawn(move || r.into_iter().for_each(|f| {
                if let Err(x) = f() {
                    eprintln!("{x}");
                    aviso(&explicar(&x));
                }
            })));
            Some(t)
        });
        Self(t, h)
    }
    fn pon(&self, n: usize, f: impl FnOnce() -> R + Send + 'static) -> R {
        self.0[n].as_ref().map_or(Ok(()), |t| t.send(Box::new(f)).map_err(|x| x.to_string()))
    }
    /// Al cerrar se termina lo pedido; la app espera un momento y no más.
    fn cerrar(&mut self) {
        self.0 = [None, None, None, None];
        self.1.drain(..).for_each(|h| drop(h.join()));
    }
}
const BT: usize = 0;
const SIM: usize = 1;
const PROCESOS: usize = 3;
const EQUIPO: usize = 2;

fn main() {
    let mut filas = Filas::nuevas();
    let z = &filas;
    hilo(red::vigilar);
    // No depende de la red: el chip está o no está.
    hilo(|| emitir(json!({"t": "nfc", "v": std::fs::read_dir(std::env::var("LIBILOS_NFC").unwrap_or("/sys/class/nfc".into())).is_ok_and(|mut d| d.next().is_some())})));
    hilo(|| drop(usb::publicar()));
    servir(|o, v| {
        let s = |k: &str| v[k].as_str().unwrap_or_default().to_string();
        let b = |k: &str| v[k].as_bool().unwrap_or(false);
        match o {
            "poner" => preferencia(&v["v"]),
            // Wi-Fi
            "wifi" => red::encender(b("v")),
            "redes" => aparte(red::buscar),
            "guardadas" => red::publicar_guardadas(),
            "conectar" => { let (n, c, g, h) = (s("ssid"), s("clave"), s("seguridad"), b("oculta")); aparte(move || red::conectar(&n, &c, &g, h)) }
            "olvidar" => red::olvidar(&s("ruta")),
            "auto" => red::automatica(&s("ruta"), b("v")),
            "ip" => { let r = s("ruta"); aparte(move || ip::publicar(&r)) }
            "ip_poner" => { let (r, f, i, m, p) = (s("ruta"), b("fija"), s("ip"), s("mascara"), s("puerta")); let d: Vec<String> = v["dns"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect(); aparte(move || ip::poner(&r, f, &i, &m, &p, &d)) }
            "ip_bootp" => { let r = s("ruta"); aparte(move || ip::bootp(&r)) }
            "ip6_poner" => { let (r, m, q, i, n, p) = (s("ruta"), s("modo"), b("privada"), s("ip"), s("prefijo"), s("puerta")); let d: Vec<String> = v["dns"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect(); aparte(move || ip::poner6(&r, &m, q, &i, &n, &p, &d)) }
            "proxy_poner" => { let (r, x) = (s("ruta"), v["v"].clone()); aparte(move || ip::poner_proxy(&r, &x)) }
            "secreto" => { let (r, c) = (s("ruta"), s("clave")); aparte(move || red::secreto(&r, &c)) }
            "compartir_leer" => red::compartida(),
            "compartir_poner" => red::poner_compartida(&s("nombre"), &s("clave")),
            "compartir" => aparte({ let x = b("v"); move || red::compartir(x) }),
            // Bluetooth
            "bt" => { let x = b("v"); z.pon(BT, move || bt::encender(x)) }
            "bt_buscar" => aparte({ let x = b("v"); move || bt::buscar(x, true) }),
            "bt_vincular" => aparte({ let x = s("ruta"); move || bt::vincular(&x) }),
            "bt_responder" => { bt::responder(b("v")); Ok(()) }
            "bt_conectar" => aparte({ let (x, y) = (s("ruta"), b("v")); move || bt::conectar(&x, y) }),
            "bt_olvidar" => { let x = s("ruta"); z.pon(BT, move || bt::olvidar(&x)) }
            "bt_nombre" => { let (x, y) = (s("ruta"), s("nombre")); z.pon(BT, move || bt::renombrar(&x, &y)) }
            // Cable
            "usb" => aparte(usb::publicar),
            "usb_poner" => aparte({ let x = b("v"); move || usb::encender(x) }),
            // Apps Android
            "android" => aparte(android::publicar),
            "android_iniciar" => aparte(android::iniciar),
            "android_detener" => aparte(android::detener),
            "android_permiso" => aparte({ let (r, x) = (s("recurso"), b("v")); move || android::permiso(&r, x) }),
            "android_config" => aparte({ let (k, x) = (s("clave"), s("valor")); move || android::configurar(&k, &x) }),
            // SIM
            "sim" => z.pon(SIM, move || { sim::publicar(); Ok(()) }),
            "datos" => { let m = json!({"o": "poner", "v": b("v")}); z.pon(SIM, move || sim::servicio(m).map(|_| sim::publicar())) }
            "viaje" => { let m = json!({"o": "viaje", "v": b("v")}); z.pon(SIM, move || sim::servicio(m).map(|_| sim::publicar())) }
            "apn" => { let m = json!({"o": "apn", "apn": s("apn"), "usuario": s("usuario"), "clave": s("clave")}); z.pon(SIM, move || sim::servicio(m).map(|_| sim::publicar())) }
            "sim_pin" => { let (r, q, p, n) = (s("ruta"), s("que"), s("pin"), s("nuevo")); z.pon(SIM, move || sim::pin(&r, &q, &p, &n)) }
            "operadores" => { let r = s("ruta"); aparte(move || sim::buscar(&r)) }
            "registrar" => { let (r, x) = (s("ruta"), s("codigo")); aparte(move || sim::registrar(&r, &x)) }
            "sim_ranura" => { let (r, x) = (s("ruta"), v["v"].as_u64().unwrap_or(1) as u32); aparte(move || sim::ranura(&r, x)) }
            "sim_red" => { let (r, x) = (s("ruta"), s("v")); z.pon(SIM, move || sim::red(&r, &x)) }
            "espera" => { let (r, x) = (s("ruta"), v["v"].as_bool()); aparte(move || sim::espera(&r, x)) }
            "ussd" => { let (r, x) = (s("ruta"), s("v")); aparte(move || sim::codigo(&r, &x)) }
            "fuentes" => aparte(fuentes::publicar),
            "fuente_poner" => { let r = s("ruta"); aparte(move || fuentes::poner(&r)) }
            // Sonido y pantalla
            "sonido" => sistema::sonido(),
            "volumen" => sistema::volumen(v["v"].as_f64().unwrap_or(0.0)),
            "probar" => sistema::probar(&s("tono"), v["vol"].as_f64().unwrap_or(70.0), b("vibra")),
            "brillo" => sistema::brillo(v["v"].as_f64().unwrap_or(50.0)),
            "pantalla" => { emitir(json!({"t": "pantalla", "brillo": sistema::leer_brillo()})); Ok(()) }
            // Hora, idioma, espacio, apps
            "fecha" => z.pon(EQUIPO, move || sistema::fecha()),
            "zonas" => sistema::zonas(),
            "zona" => { let x = s("v"); z.pon(EQUIPO, move || sistema::poner_zona(&x)) }
            "hora_auto" => { let x = b("v"); z.pon(EQUIPO, move || sistema::hora_auto(x)) }
            "hora" => { let x = v["v"].as_i64().unwrap_or(0); z.pon(EQUIPO, move || sistema::hora(x)) }
            "idioma" => { let x = s("v"); z.pon(EQUIPO, move || sistema::idioma(&x)) }
            "espacio" => aparte(sistema::espacio),
            "liberar" => aparte(sistema::liberar),
            "apps" => sistema::apps(),
            "app_info" => aparte({ let x = s("id"); move || sistema::app_info(&x) }),
            "procesos" => { let x = b("v"); z.pon(PROCESOS, move || if x { procesos::empezar() } else { procesos::publicar() }) }
            "forzar" => aparte({ let x = s("id"); move || procesos::forzar(&x) }),
            "permiso" => sistema::permiso(&s("id"), &s("permiso"), b("v")),
            // Equipo
            "info" => aparte(|| { emitir(json!({"t": "info", "v": equipo::info()})); Ok(()) }),
            "bateria" => z.pon(EQUIPO, move || { emitir(json!({"t": "bateria", "v": equipo::bateria()})); Ok(()) }),
            "energia" => { let x = s("v"); z.pon(EQUIPO, move || sistema::energia(&x)) }
            "copias" => copias::publicar(),
            "copia_crear" => aparte({ let c = s("clave"); move || copias::crear(&c) }),
            "copia_restaurar" => aparte({ let (r, c) = (s("ruta"), s("clave")); move || copias::restaurar(&r, &c) }),
            "copia_borrar" => copias::borrar(&s("ruta")),
            "imagenes" => sistema::imagenes(),
            "actualizar_estado" => sistema::actualizar("Estado"),
            "actualizar_buscar" => aparte(|| sistema::actualizar("Buscar")),
            "actualizar_deshacer" => aparte(|| sistema::actualizar("Deshacer")),
            "actualizar" => aparte(|| sistema::actualizar("Actualizar")),
            // Bloqueo
            "clave" => aparte({ let x = v["v"].clone(); move || { let r = red::clave(x)?; emitir(json!({"t": "clave", "v": r})); Ok(()) } }),
            _ => Err(format!("orden desconocida: {o}")),
        }
    });
    filas.cerrar();
}
