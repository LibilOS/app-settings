//! Pasar archivos por el cable USB. El trabajo lo hace el servicio `libilos-usb`; aquí solo se enciende, se apaga y se muestra.
use crate::sistema::salida;
use libilos_kit::{emitir, json, leer_json, Value, R};
use std::{fs, path::PathBuf, thread::sleep, time::Duration};
const UNIDAD: &str = "libilos-usb.service";
fn sis(p: &str) -> PathBuf { PathBuf::from(std::env::var("LIBILOS_USB").unwrap_or("/".into())).join(p) }
fn hay(d: &str, f: impl Fn(&str) -> bool) -> bool { fs::read_dir(sis(d)).into_iter().flatten().flatten().any(|x| f(&x.file_name().to_string_lossy())) }
fn activo() -> bool { salida("systemctl", &["is-active", UNIDAD]).is_ok() }
fn estado() -> Value {
    // Con el cable quitado, el controlador sigue diciendo «configured»: manda el conector.
    let cable = if hay("sys/class/typec", |_| true) { hay("sys/class/typec", |n| n.ends_with("-partner")) } else { true };
    json!({"t": "usb", "hay": hay("sys/class/udc", |_| true), "cable": cable, "v": activo(), "listo": leer_json(&sis("run/libilos-usb/estado"))})
}
pub fn publicar() -> R { emitir(estado()); Ok(()) }
pub fn encender(v: bool) -> R {
    if v && estado()["cable"] != true {
        publicar()?;
        return Err("Conecta primero el teléfono a la computadora con un cable.".into());
    }
    let r = salida("systemctl", &[if v { "start" } else { "stop" }, UNIDAD]);
    if v && r.is_ok() {
        // El servicio avisa cuando la computadora ya puede entrar.
        for _ in 0..80 {
            sleep(Duration::from_millis(250));
            if sis("run/libilos-usb/estado").exists() || !activo() { break }
        }
    }
    publicar()?;
    if r.is_err() || (v && !activo()) { return Err(if v { "No se pudo encender. Desconecta el cable, vuelve a conectarlo e inténtalo otra vez." } else { "No se pudo apagar. Quita el cable y se cerrará solo." }.into()) }
    Ok(())
}
