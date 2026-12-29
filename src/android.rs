//! Sección «Apps Android» en Ajustes: consulta y controla `org.libilos.Android1`.
use libilos_kit::{bus, emitir, json, Value, R};
use std::env;

const BUS: &str = "org.libilos.Android1";
const RUTA: &str = "/org/libilos/Android1";

fn proxy() -> R<zbus::blocking::Proxy<'static>> {
    let c = bus::sesion()?;
    bus::proxy(&c, BUS, RUTA, BUS)
}

pub fn publicar() -> R {
    let home = env::var("HOME").unwrap_or_default();
    let Ok(p) = proxy() else {
        emitir(json!({"t": "android", "hay": false}));
        return Ok(());
    };
    let Ok(txt) = p.call::<_, _, String>("Estado", &()) else {
        emitir(json!({"t": "android", "hay": false}));
        return Ok(());
    };
    let mut v: Value = txt.parse().unwrap_or(Value::Null);
    if !v.is_object() {
        emitir(json!({"t": "android", "hay": false}));
        return Ok(());
    }
    v["t"] = json!("android");
    v["hay"] = json!(true);
    v["home"] = json!(home);
    emitir(v);
    Ok(())
}

pub fn iniciar() -> R {
    let p = proxy().map_err(|e| bus::explicar(&e))?;
    p.call::<_, _, ()>("Iniciar", &()).map_err(|e| bus::explicar(&e.to_string()))?;
    publicar()
}

pub fn detener() -> R {
    let p = proxy().map_err(|e| bus::explicar(&e))?;
    p.call::<_, _, ()>("Detener", &()).map_err(|e| bus::explicar(&e.to_string()))?;
    publicar()
}

pub fn permiso(recurso: &str, activo: bool) -> R {
    let p = proxy().map_err(|e| bus::explicar(&e))?;
    p.call::<_, _, ()>("CambiarPermiso", &(recurso, activo)).map_err(|e| bus::explicar(&e.to_string()))?;
    publicar()
}

pub fn configurar(clave: &str, valor: &str) -> R {
    let p = proxy().map_err(|e| bus::explicar(&e))?;
    p.call::<_, _, ()>("Configurar", &(clave, valor)).map_err(|e| bus::explicar(&e.to_string()))?;
    publicar()
}
