//! Núcleo de Ajustes. Cada módulo atiende una parte del sistema; aquí solo se reparten las órdenes.
mod bt;
mod copias;
mod equipo;
mod red;
mod sim;
mod sistema;
use libilos_kit::{aviso, config, emitir, escribir, explicar, hilo, json, leer_json, servir, Value, R};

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

fn main() {
    hilo(red::vigilar);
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
            "secreto" => { let (r, c) = (s("ruta"), s("clave")); aparte(move || red::secreto(&r, &c)) }
            "compartir_leer" => red::compartida(),
            "compartir_poner" => red::poner_compartida(&s("nombre"), &s("clave")),
            "compartir" => aparte({ let x = b("v"); move || red::compartir(x) }),
            // Bluetooth
            "bt" => bt::encender(b("v")),
            "bt_buscar" => aparte({ let x = b("v"); move || bt::buscar(x) }),
            "bt_vincular" => aparte({ let x = s("ruta"); move || bt::vincular(&x) }),
            "bt_responder" => { bt::responder(b("v")); Ok(()) }
            "bt_conectar" => aparte({ let (x, y) = (s("ruta"), b("v")); move || bt::conectar(&x, y) }),
            "bt_olvidar" => bt::olvidar(&s("ruta")),
            "bt_nombre" => bt::renombrar(&s("ruta"), &s("nombre")),
            // SIM
            "sim" => { sim::publicar(); Ok(()) }
            "datos" => sim::servicio(json!({"o": "poner", "v": b("v")})).map(|_| sim::publicar()),
            "viaje" => sim::servicio(json!({"o": "viaje", "v": b("v")})).map(|_| sim::publicar()),
            "apn" => sim::servicio(json!({"o": "apn", "apn": s("apn"), "usuario": s("usuario"), "clave": s("clave")})).map(|_| sim::publicar()),
            "sim_pin" => sim::pin(&s("ruta"), &s("que"), &s("pin"), &s("nuevo")),
            "sim_red" => sim::red(&s("ruta"), &s("v")),
            // Sonido y pantalla
            "sonido" => sistema::sonido(),
            "volumen" => sistema::volumen(v["v"].as_f64().unwrap_or(0.0)),
            "probar" => sistema::probar(&s("tono"), v["vol"].as_f64().unwrap_or(70.0), b("vibra")),
            "brillo" => sistema::brillo(v["v"].as_f64().unwrap_or(50.0)),
            "pantalla" => { emitir(json!({"t": "pantalla", "brillo": sistema::leer_brillo()})); Ok(()) }
            // Hora, idioma, espacio, apps
            "fecha" => sistema::fecha(),
            "zonas" => sistema::zonas(),
            "zona" => sistema::poner_zona(&s("v")),
            "hora_auto" => sistema::hora_auto(b("v")),
            "hora" => sistema::hora(v["v"].as_i64().unwrap_or(0)),
            "idioma" => sistema::idioma(&s("v")),
            "espacio" => aparte(sistema::espacio),
            "liberar" => aparte(sistema::liberar),
            "apps" => sistema::apps(),
            "app_info" => aparte({ let x = s("id"); move || sistema::app_info(&x) }),
            "permiso" => sistema::permiso(&s("id"), &s("permiso"), b("v")),
            // Equipo
            "info" => aparte(|| { emitir(json!({"t": "info", "v": equipo::info()})); Ok(()) }),
            "bateria" => { emitir(json!({"t": "bateria", "v": equipo::bateria()})); Ok(()) }
            "energia" => sistema::energia(&s("v")),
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
}
