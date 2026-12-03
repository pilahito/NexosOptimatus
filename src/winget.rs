//! Instalar, desinstalar y actualizar apps con winget (Windows Package Manager, oficial de Microsoft).
//! Opciones verificadas en la documentación de Microsoft Learn (winget install / export).

use crate::sistema::ejecutar;
use std::collections::HashSet;

/// ¿Está winget instalado? Devuelve su versión.
pub fn version() -> Option<String> {
    let s = ejecutar("winget", &["--version"]);
    let v = s.texto.trim().to_string();
    if s.ok && !v.is_empty() { Some(v) } else { None }
}

/// IDs (en minúsculas) de los paquetes instalados que winget reconoce.
/// Usa `winget export`, que da los IDs exactos; `winget list` los recorta en pantallas estrechas.
pub fn instalados() -> HashSet<String> {
    let ruta = std::env::temp_dir().join("nexos-winget-export.json");
    let _ = std::fs::remove_file(&ruta);
    let r = ruta.to_string_lossy().to_string();
    ejecutar("winget", &["export", "-o", &r, "--accept-source-agreements", "--disable-interactivity"]);
    let texto = std::fs::read_to_string(&ruta).unwrap_or_default();
    let _ = std::fs::remove_file(&ruta);
    ids_de_export(&texto)
}

/// Saca cada "PackageIdentifier" del JSON de `winget export` sin depender de su formato exacto.
pub fn ids_de_export(json: &str) -> HashSet<String> {
    let mut ids = HashSet::new();
    let clave = "\"PackageIdentifier\"";
    let mut resto = json;
    while let Some(i) = resto.find(clave) {
        resto = &resto[i + clave.len()..];
        let Some(dos_puntos) = resto.find(':') else { break };
        let tras = &resto[dos_puntos + 1..];
        let Some(a) = tras.find('"') else { break };
        let tras = &tras[a + 1..];
        let Some(b) = tras.find('"') else { break };
        ids.insert(tras[..b].to_lowercase());
        resto = &tras[b + 1..];
    }
    ids
}

/// Separa «msstore:9NKSQGP7F2NH» en (ID, Some("msstore")). Los demás vienen del repositorio de winget.
pub fn partes(id: &str) -> (&str, Option<&str>) {
    match id.split_once(':') {
        Some((fuente, resto)) => (resto, Some(fuente)),
        None => (id, None),
    }
}

/// Un ID válido: Editor.Nombre con letras, números y . _ - +, o «msstore:» + código de producto de la Store.
pub fn id_valido(id: &str) -> bool {
    match partes(id) {
        (codigo, Some("msstore")) => codigo.len() == 12 && codigo.chars().all(|c| c.is_ascii_alphanumeric()),
        (_, Some(_)) => false,
        (n, None) => !n.is_empty() && n.contains('.') && n.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '+')),
    }
}

/// ID tal como aparece en `winget export` (sin la fuente), en minúsculas.
pub fn id_export(id: &str) -> String {
    partes(id).0.to_lowercase()
}

fn args_paquete<'a>(accion: &'a str, id: &'a str) -> Vec<&'a str> {
    let (codigo, fuente) = partes(id);
    let mut v = vec![accion, "--id", codigo, "-e"];
    if let Some(f) = fuente {
        v.extend(["--source", f]);
    }
    v
}

fn resultado(s: crate::sistema::Salida) -> Result<String, String> {
    let limpio = crate::herramientas::limpiar_salida(&s.texto);
    // winget dibuja barras de progreso y una ruleta: se quitan esas líneas.
    let util: String = limpio
        .lines()
        .filter(|l| !l.contains('█') && !l.contains('▒') && !matches!(l.trim(), "-" | "\\" | "|" | "/"))
        .collect::<Vec<_>>()
        .join("\n");
    let r = crate::herramientas::resumen(&util, 1);
    if s.ok { Ok(if r.is_empty() { "hecho.".into() } else { r }) } else { Err(if r.is_empty() { "falló sin mensaje.".into() } else { r }) }
}

pub fn instalar(id: &str) -> Result<String, String> {
    if !id_valido(id) {
        return Err(format!("ID no válido: {id}"));
    }
    let mut a = args_paquete("install", id);
    a.extend(["--silent", "--accept-package-agreements", "--accept-source-agreements", "--disable-interactivity"]);
    resultado(ejecutar("winget", &a))
}

pub fn desinstalar(id: &str) -> Result<String, String> {
    if !id_valido(id) {
        return Err(format!("ID no válido: {id}"));
    }
    let mut a = args_paquete("uninstall", id);
    a.extend(["--silent", "--accept-source-agreements", "--disable-interactivity"]);
    resultado(ejecutar("winget", &a))
}

fn args_actualizar_app(id: &str) -> Option<Vec<&str>> {
    if !id_valido(id) {
        return None;
    }
    let mut args = args_paquete("upgrade", id);
    if partes(id).1.is_none() {
        args.extend(["--source", "winget"]);
    }
    args.extend(["--silent", "--disable-interactivity"]);
    Some(args)
}

/// Solicita una actualización para un único paquete, sin aceptar licencias por el usuario.
pub fn actualizar_app(id: &str) -> Result<String, String> {
    let args = args_actualizar_app(id).ok_or_else(|| format!("ID no válido: {id}"))?;
    resultado(ejecutar("winget", &args))
}

/// Actualiza todas las apps que winget sabe actualizar.
pub fn actualizar_todo() -> Result<String, String> {
    resultado(ejecutar(
        "winget",
        &["upgrade", "--all", "--silent", "--accept-package-agreements", "--accept-source-agreements", "--disable-interactivity"],
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps_winget::{APPS, CATEGORIAS};

    #[test]
    fn actualiza_solo_el_id_exacto_en_su_fuente() {
        let a = args_actualizar_app("Microsoft.PowerToys").unwrap();
        assert_eq!(a, ["upgrade", "--id", "Microsoft.PowerToys", "-e", "--source", "winget", "--silent", "--disable-interactivity"]);
        let a = args_actualizar_app("msstore:9NKSQGP7F2NH").unwrap();
        assert_eq!(a, ["upgrade", "--id", "9NKSQGP7F2NH", "-e", "--source", "msstore", "--silent", "--disable-interactivity"]);
        assert!(args_actualizar_app("--all").is_none());
    }

    #[test]
    fn lee_ids_del_export() {
        let j = r#"{"Sources":[{"Packages":[{"PackageIdentifier" : "Valve.Steam"},{"PackageIdentifier":"7zip.7zip","Version":"24.08"}]}]}"#;
        let ids = ids_de_export(j);
        assert!(ids.contains("valve.steam"));
        assert!(ids.contains("7zip.7zip"));
        assert_eq!(ids.len(), 2);
        assert!(ids_de_export("").is_empty());
    }

    #[test]
    fn todos_los_ids_del_catalogo_son_validos() {
        assert!(APPS.len() > 200);
        for a in APPS {
            assert!(id_valido(a.id), "{} tiene un ID raro: {}", a.nombre, a.id);
            assert!(CATEGORIAS.contains(&a.cat), "{} con categoría desconocida", a.nombre);
            assert!(!a.desc_es.trim().is_empty(), "{} sin descripción en español", a.nombre);
        }
        assert!(!id_valido("Valve.Steam & calc"));
        assert!(id_valido("msstore:9NKSQGP7F2NH"));
        assert!(!id_valido("otra:9NKSQGP7F2NH"));
        assert_eq!(args_paquete("install", "msstore:9NKSQGP7F2NH"), vec!["install", "--id", "9NKSQGP7F2NH", "-e", "--source", "msstore"]);
        assert_eq!(id_export("msstore:9NKSQGP7F2NH"), "9nksqgp7f2nh");
        assert!(!id_valido("--source"));
    }
}
