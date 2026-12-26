//! Copias de seguridad cifradas. Se arma una carpeta temporal, se empaqueta y se cifra con GnuPG y la contraseña.
use libilos_kit::{carpeta, casa, config, datos, e, emitir, json, rusqlite, Value, R};
use std::{fs, io::Write, os::unix::fs::PermissionsExt, path::{Path, PathBuf}, process::{Command, Stdio}, time::UNIX_EPOCH};

pub fn sitio() -> PathBuf {
    carpeta("DOCUMENTS", "Documentos").join("Copias de LibilOS")
}
pub fn publicar() -> R {
    let mut l: Vec<Value> = fs::read_dir(sitio()).into_iter().flatten().flatten().filter(|x| x.path().extension().is_some_and(|k| k == "libilos")).filter_map(|x| {
        let m = x.metadata().ok()?;
        Some(json!({"ruta": x.path(), "nombre": x.path().file_stem()?.to_string_lossy(), "b": m.len(), "hora": m.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_secs()}))
    }).collect();
    l.sort_by_key(|x| std::cmp::Reverse(x["hora"].as_u64()));
    emitir(json!({"t": "copias", "v": l}));
    Ok(())
}
struct Temporal(PathBuf);
impl Temporal {
    fn nueva() -> R<Self> {
        // Cada una con su nombre: restaurar crea otra copia mientras usa la suya.
        static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let d = datos().join(format!(".copia-{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).map_err(e)?;
        fs::set_permissions(&d, fs::Permissions::from_mode(0o700)).map_err(e)?;
        Ok(Self(d))
    }
}
impl Drop for Temporal {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
/// Las bases se copian con SQLite: copiar el archivo mientras una app escribe podría dejarlo a medias.
fn reunir(de: &Path, a: &Path) -> R {
    fs::create_dir_all(a).map_err(e)?;
    for x in fs::read_dir(de).into_iter().flatten().flatten() {
        let (r, n) = (x.path(), x.file_name().to_string_lossy().into_owned());
        if n.starts_with(".copia-") || n.ends_with("-wal") || n.ends_with("-shm") || n.ends_with(".tmp") || n == "mapas" || n == "navegador" {
            continue;
        }
        let t = x.file_type().map_err(e)?;
        if t.is_dir() {
            reunir(&r, &a.join(&n))?;
        } else if t.is_file() && n.ends_with(".db") {
            rusqlite::Connection::open(&r).and_then(|c| c.execute("VACUUM INTO ?1", [a.join(&n).to_string_lossy()])).map_err(e)?;
        } else if t.is_file() {
            fs::copy(&r, a.join(&n)).map_err(e)?;
        }
    }
    Ok(())
}
/// La contraseña va por la entrada estándar: en los argumentos la verían otros programas.
fn gpg(d: &Path, clave: &str, a: &[&str]) -> R<bool> {
    let g = d.join("gpg");
    fs::create_dir_all(&g).map_err(e)?;
    fs::set_permissions(&g, fs::Permissions::from_mode(0o700)).map_err(e)?;
    let mut h = Command::new("gpg").arg("--homedir").arg(&g).args(["--batch", "--yes", "--quiet", "--pinentry-mode", "loopback", "--passphrase-fd", "0"]).args(a).stdin(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|_| "Falta GnuPG para cifrar la copia.")?;
    h.stdin.take().ok_or("sin entrada")?.write_all(format!("{clave}\n").as_bytes()).map_err(e)?;
    let r = h.wait().map_err(e)?.success();
    let _ = Command::new("gpgconf").arg("--homedir").arg(&g).args(["--kill", "all"]).status();
    Ok(r)
}
fn hacer(clave: &str, nombre: &str) -> R<PathBuf> {
    let t = Temporal::nueva()?;
    let c = t.0.join("copia");
    reunir(&datos(), &c.join("datos"))?;
    reunir(&config(), &c.join("config"))?;
    reunir(&carpeta("MUSIC", "Música").join("Grabaciones"), &c.join("grabaciones"))?;
    fs::write(c.join("copia.json"), json!({"formato": 1, "hora": libilos_kit::ahora()}).to_string()).map_err(e)?;
    let tar = t.0.join("copia.tar.gz");
    if !Command::new("tar").arg("-czf").arg(&tar).arg("-C").arg(&c).arg(".").status().map_err(e)?.success() {
        return Err("No se pudo reunir los datos.".into());
    }
    fs::create_dir_all(sitio()).map_err(e)?;
    let f = sitio().join(format!("{nombre} {}.libilos", libilos_kit::jiff::Zoned::now().strftime("%Y-%m-%d %H.%M.%S")));
    if !gpg(&t.0, clave, &["--symmetric", "--cipher-algo", "AES256", "--s2k-mode", "3", "--s2k-count", "65011712", "--output", &f.to_string_lossy(), &tar.to_string_lossy()])? {
        return Err("No se pudo cifrar la copia.".into());
    }
    Ok(f)
}
pub fn crear(clave: &str) -> R {
    emitir(json!({"t": "copia_fase", "v": "Creando la copia"}));
    let r = hacer(clave, "Copia");
    emitir(json!({"t": "copia_fase", "v": ""}));
    r?;
    libilos_kit::aviso("Copia guardada en Documentos.");
    publicar()
}
/// Un nombre que sale de la carpeta podría sobrescribir otros archivos: se rechaza la copia entera.
fn segura(lista: &str) -> bool {
    lista.lines().all(|l| !l.starts_with('/') && !l.split('/').any(|p| p == ".."))
}
pub fn restaurar(ruta: &str, clave: &str) -> R {
    emitir(json!({"t": "copia_fase", "v": "Restaurando"}));
    let r = (|| {
        let t = Temporal::nueva()?;
        let tar = t.0.join("vuelta.tar.gz");
        if !gpg(&t.0, clave, &["--output", &tar.to_string_lossy(), "--decrypt", ruta])? {
            return Err("La contraseña no coincide o el archivo está dañado.".to_string());
        }
        let l = Command::new("tar").arg("-tzf").arg(&tar).output().map_err(e)?;
        let v = t.0.join("vuelta");
        fs::create_dir_all(&v).map_err(e)?;
        if !segura(&String::from_utf8_lossy(&l.stdout)) || !Command::new("tar").args(["--no-same-owner", "-xzf"]).arg(&tar).arg("-C").arg(&v).status().map_err(e)?.success() || libilos_kit::leer_json(&v.join("copia.json"))["formato"] != 1 {
            return Err("Ese archivo no es una copia de LibilOS.".into());
        }
        hacer(clave, "Antes de restaurar")?;
        if !v.join("datos").is_dir() {
            return Err("Ese archivo no es una copia de LibilOS.".into());
        }
        for (de, a) in [("datos", datos()), ("config", config()), ("grabaciones", carpeta("MUSIC", "Música").join("Grabaciones"))] {
            poner(&v.join(de), &a)?;
        }
        Ok(())
    })();
    emitir(json!({"t": "copia_fase", "v": ""}));
    r?;
    let _ = casa();
    libilos_kit::aviso("Datos restaurados. Reinicia para que todas las apps los usen.");
    publicar()
}
fn poner(de: &Path, a: &Path) -> R {
    fs::create_dir_all(a).map_err(e)?;
    for x in fs::read_dir(de).into_iter().flatten().flatten() {
        let (r, f) = (x.path(), a.join(x.file_name()));
        let t = x.file_type().map_err(e)?;
        if t.is_dir() {
            poner(&r, &f)?;
        } else if t.is_file() {
            // El diario de la base anterior no debe aplicarse sobre la restaurada.
            for s in ["-wal", "-shm"] {
                let _ = fs::remove_file(format!("{}{s}", f.to_string_lossy()));
            }
            let tmp = f.with_extension("tmp");
            fs::copy(&r, &tmp).and_then(|_| fs::rename(&tmp, &f)).map_err(e)?;
        }
    }
    Ok(())
}
pub fn borrar(ruta: &str) -> R {
    let p = Path::new(ruta);
    if p.parent() != Some(&sitio()) || p.extension().is_none_or(|x| x != "libilos") {
        return Err("Ese archivo no es una copia de LibilOS.".into());
    }
    fs::remove_file(p).map_err(e)?;
    publicar()
}
#[cfg(test)]
mod pruebas {
    #[test]
    fn rechaza_rutas_que_salen() {
        assert!(super::segura("./\n./datos/a.db") && !super::segura("./a/../../b") && !super::segura("/etc/x"));
    }
}
