//! Fuentes del sistema que sirven para la interfaz. Las nuevas aparecen al instalarlas o al copiarlas a ~/.local/share/fonts.
use libilos_kit::{aviso, e, emitir, json, Value, R};
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}, process::Command};

pub fn lista() -> Value {
    let o = Command::new("fc-list").args(["--format", "%{family[0]}\t%{style[0]}\t%{slant}\t%{spacing}\t%{file}\n", ":lang=es:scalable=true"]).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
    agrupa(&o)
}
fn nombre(p: &Path) -> Option<String> {
    let o = Command::new("fc-scan").args(["--format", "%{family[0]}\n"]).arg(p).output().ok()?;
    String::from_utf8_lossy(&o.stdout).lines().next().map(str::trim).filter(|x| !x.is_empty()).map(String::from)
}
fn mias() -> PathBuf {
    libilos_kit::casa().join(".local/share/fonts")
}
/// Archivos de fuente en Descargas que todavía no se han añadido.
fn nuevas() -> Value {
    let d = libilos_kit::carpeta("DOWNLOAD", "Descargas");
    let l = fs::read_dir(d).into_iter().flatten().flatten().map(|x| x.path()).filter(|p| es_fuente(p) && p.file_name().is_some_and(|n| !mias().join(n).exists()));
    json!(l.take(30).filter_map(|p| Some(json!({"n": format!("{}, {}", nombre(&p)?, p.file_stem()?.to_string_lossy()), "ruta": p.to_string_lossy()}))).collect::<Vec<_>>())
}
fn es_fuente(p: &Path) -> bool {
    p.extension().is_some_and(|x| x.eq_ignore_ascii_case("ttf") || x.eq_ignore_ascii_case("otf"))
}
pub fn publicar() -> R {
    emitir(json!({"t": "fuentes", "v": lista()}));
    emitir(json!({"t": "fuentes_nuevas", "v": nuevas()}));
    Ok(())
}
pub fn poner(r: &str) -> R {
    let p = Path::new(r);
    if !es_fuente(p) || fs::metadata(p).map_err(e)?.len() > 40_000_000 || nombre(p).is_none() {
        return Err("Ese archivo no es una fuente.".into());
    }
    fs::create_dir_all(mias()).map_err(e)?;
    fs::copy(p, mias().join(p.file_name().unwrap_or_default())).map_err(e)?;
    let _ = Command::new("fc-cache").arg(mias()).status();
    aviso("Fuente añadida");
    publicar()
}
/// Una entrada por familia, con sus archivos rectos. Las de ancho fijo van al final y las condensadas no se ofrecen.
fn agrupa(t: &str) -> Value {
    let mut m: BTreeMap<(bool, String), Vec<String>> = BTreeMap::new();
    for l in t.lines() {
        let c: Vec<&str> = l.split('\t').collect();
        let [f, estilo, inclina, ancho, ruta] = c[..] else { continue };
        let feo = ["Condensed", "Narrow", "Italic", "Oblique", "ExtraLight", "Thin"].iter().any(|x| estilo.contains(x) || f.contains(x));
        if !inclina.is_empty() && inclina != "0" || feo || !(ruta.ends_with(".ttf") || ruta.ends_with(".otf")) {
            continue;
        }
        let l = m.entry((ancho == "100" || f.contains("Mono"), f.to_string())).or_default();
        if !l.iter().any(|x| x == ruta) {
            l.push(ruta.to_string());
        }
    }
    json!(m.into_iter().filter(|x| x.0.1 != "Gabarito").map(|((_, n), a)| json!({"n": n, "archivos": a})).collect::<Vec<_>>())
}
#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn una_por_familia() {
        let t = "DejaVu Sans\tBook\t0\t\t/f/a.ttf\nDejaVu Sans\tBold\t0\t\t/f/b.ttf\nDejaVu Sans\tOblique\t110\t\t/f/c.ttf\nNoto Sans Mono\tRegular\t0\t100\t/f/m.ttf\nGabarito\tRegular\t0\t\t/f/g.ttf\nRaro\tRegular\t0\t\t/f/r.pcf\nZeta\tRegular\t0\t\t/f/z.otf\n";
        assert_eq!(agrupa(t), json!([{"n": "DejaVu Sans", "archivos": ["/f/a.ttf", "/f/b.ttf"]}, {"n": "Zeta", "archivos": ["/f/z.otf"]}, {"n": "Noto Sans Mono", "archivos": ["/f/m.ttf"]}]));
    }
}
