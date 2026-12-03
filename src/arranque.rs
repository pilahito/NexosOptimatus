//! Programas de arranque. Se activan o desactivan con el mismo método que el
//! Administrador de tareas (claves StartupApproved), sin borrar la entrada original.

use crate::sistema::ejecutar;

#[derive(Clone, Debug)]
pub struct Entrada {
    pub nombre: String,
    pub comando: String,
    pub origen: &'static str,
    /// Clave StartupApproved donde se guarda el estado.
    pub aprobada: &'static str,
    pub activa: bool,
}

const FUENTES: [(&str, &str, &str); 3] = [
    (
        r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
        "Usuario",
        r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
    ),
    (
        r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Run",
        "Equipo",
        r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
    ),
    (
        r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run",
        "Equipo (32 bits)",
        r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run32",
    ),
];

/// Nombres que conviene mantener (audio, gráficos, red, seguridad, nube).
const RECOMENDADO: [&str; 9] =
    ["realtek", "nvidia", "amd", "intel", "securityhealth", "google drive", "googledrivefs", "waves", "dolby"];

pub fn recomendado_mantener(e: &Entrada) -> bool {
    let t = format!("{} {}", e.nombre, e.comando).to_lowercase();
    RECOMENDADO.iter().any(|r| t.contains(r))
}

/// Separa "  Nombre con espacios    REG_SZ    valor" en (nombre, tipo, valor).
pub fn parse_linea(l: &str) -> Option<(String, String, String)> {
    for tipo in ["REG_EXPAND_SZ", "REG_SZ", "REG_BINARY"] {
        let marca = format!("    {tipo}");
        if let Some(pos) = l.find(&marca) {
            let nombre = l[..pos].trim();
            if nombre.is_empty() {
                return None;
            }
            let valor = l[pos + marca.len()..].trim();
            return Some((nombre.to_string(), tipo.to_string(), valor.to_string()));
        }
    }
    None
}

/// El primer byte del valor binario: par = activo (02), impar = desactivado (03).
pub fn binario_activo(hex: &str) -> bool {
    u8::from_str_radix(hex.get(..2).unwrap_or("02"), 16).map(|b| b % 2 == 0).unwrap_or(true)
}

pub fn listar() -> Vec<Entrada> {
    let mut v = Vec::new();
    for (clave, origen, aprobada) in FUENTES {
        let s = ejecutar("reg", &["query", clave]);
        if !s.ok {
            continue;
        }
        let estados = ejecutar("reg", &["query", aprobada]).texto;
        for l in s.texto.lines() {
            let Some((nombre, tipo, comando)) = parse_linea(l) else { continue };
            if tipo == "REG_BINARY" {
                continue;
            }
            let activa = estados
                .lines()
                .filter_map(parse_linea)
                .find(|(n, t, _)| n == &nombre && t == "REG_BINARY")
                .map(|(_, _, hex)| binario_activo(&hex))
                .unwrap_or(true);
            v.push(Entrada { nombre, comando, origen, aprobada, activa });
        }
    }
    v
}

pub fn cambiar(e: &Entrada, activar: bool) -> Result<(), String> {
    let dato = if activar { "020000000000000000000000" } else { "030000000000000000000000" };
    let s = ejecutar("reg", &["add", e.aprobada, "/v", &e.nombre, "/t", "REG_BINARY", "/d", dato, "/f"]);
    if s.ok { Ok(()) } else { Err(s.texto.trim().to_string()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nombres_con_espacios() {
        let (n, t, v) = parse_linea("    Google Drive    REG_SZ    \"C:\\Program Files\\Google\\Drive.exe\" --autostart").unwrap();
        assert_eq!(n, "Google Drive");
        assert_eq!(t, "REG_SZ");
        assert!(v.ends_with("--autostart"));
        assert!(parse_linea("HKEY_CURRENT_USER\\Software").is_none());
    }

    #[test]
    fn estado_binario() {
        assert!(binario_activo("020000000000000000000000"));
        assert!(!binario_activo("030000000000000000000000"));
        assert!(binario_activo(""));
    }

    #[test]
    fn recomienda_mantener_drivers() {
        let e = Entrada { nombre: "RtkAudUService".into(), comando: "C:\\Realtek\\x.exe".into(), origen: "", aprobada: "", activa: true };
        assert!(recomendado_mantener(&e));
    }
}
