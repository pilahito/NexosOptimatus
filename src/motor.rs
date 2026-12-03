//! Lectura y escritura de cada cambio del sistema, con diario para poder revertir.

use crate::sistema::{ejecutar, powershell};
use std::collections::HashMap;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;

/// GUID oficial del plan "Alto rendimiento" de Windows.
pub const PLAN_ALTO: &str = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";
/// GUID oficial del plan "Equilibrado".
pub const PLAN_EQUILIBRADO: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";

#[derive(Clone, Copy, Debug)]
pub enum Cambio {
    /// Valor DWORD. `def` = valor de Windows por defecto (None = el valor no existe).
    Dword { clave: &'static str, nombre: &'static str, valor: u32, def: Option<u32> },
    /// Valor de texto REG_SZ.
    Texto { clave: &'static str, nombre: &'static str, valor: &'static str, def: Option<&'static str> },
    /// Tipo de inicio de un servicio: Automatic, Manual o Disabled.
    Servicio { nombre: &'static str, inicio: &'static str, def: &'static str },
    /// Plan de energía activo.
    Plan { guid: &'static str },
    /// Hibernación del sistema (powercfg /h).
    Hibernacion { activar: bool },
    /// Clave que debe existir con valor por defecto vacío (p. ej. menú contextual clásico).
    Clave { clave: &'static str },
    /// Valor de un ajuste del plan de energía activo, con corriente alterna (powercfg /setacvalueindex).
    Powercfg { sub: &'static str, ajuste: &'static str, valor: u32, def: u32 },
}

impl Cambio {
    /// Valor que este cambio quiere dejar, en forma de texto.
    /// Resumen técnico corto para la tarjeta: «HKLM · DisableWpbtExecution = 1».
    pub fn tecnico(&self) -> String {
        let colmena = |c: &str| c.split('\\').next().unwrap_or("").to_string();
        let corto = |g: &str| if g.len() == 36 && g.matches('-').count() == 4 { format!("{}…", &g[..8]) } else { g.to_string() };
        match self {
            Cambio::Dword { clave, nombre, valor, .. } => format!("{} · {nombre} = {valor}", colmena(clave)),
            Cambio::Texto { clave, nombre, valor, .. } => format!("{} · {nombre} = \"{valor}\"", colmena(clave)),
            Cambio::Servicio { nombre, inicio, .. } => format!("svc · {nombre} → {inicio}"),
            Cambio::Plan { guid } => format!("powercfg /setactive {}", corto(guid)),
            Cambio::Hibernacion { activar } => format!("powercfg /h {}", if *activar { "on" } else { "off" }),
            Cambio::Clave { clave } => format!("{} · {}", colmena(clave), clave.rsplit('\\').next().unwrap_or(clave)),
            Cambio::Powercfg { sub, ajuste, valor, .. } => format!("powercfg {} {} = {valor}", corto(sub), corto(ajuste)),
        }
    }

    /// Ruta técnica completa, para el texto al pasar el ratón.
    pub fn ruta(&self) -> String {
        match self {
            Cambio::Dword { clave, nombre, valor, .. } => format!("{clave}\\{nombre} = {valor} (REG_DWORD)"),
            Cambio::Texto { clave, nombre, valor, .. } => format!("{clave}\\{nombre} = \"{valor}\" (REG_SZ)"),
            Cambio::Servicio { nombre, inicio, .. } => format!("Set-Service -Name {nombre} -StartupType {inicio}"),
            Cambio::Plan { guid } => format!("powercfg /setactive {guid}"),
            Cambio::Hibernacion { activar } => format!("powercfg /h {}", if *activar { "on" } else { "off" }),
            Cambio::Clave { clave } => format!("{clave} (clave)"),
            Cambio::Powercfg { sub, ajuste, valor, .. } => format!("powercfg /setacvalueindex SCHEME_CURRENT {sub} {ajuste} {valor}"),
        }
    }

    pub fn objetivo(&self) -> String {
        match self {
            Cambio::Dword { valor, .. } => valor.to_string(),
            Cambio::Texto { valor, .. } => valor.to_string(),
            Cambio::Servicio { inicio, .. } => inicio.to_string(),
            Cambio::Plan { guid } => guid.to_string(),
            Cambio::Hibernacion { activar } => if *activar { "1".into() } else { "0".into() },
            Cambio::Clave { .. } => "existe".into(),
            Cambio::Powercfg { valor, .. } => valor.to_string(),
        }
    }

    /// Valor por defecto de Windows, para desactivar sin diario.
    pub fn por_defecto(&self) -> Option<String> {
        match self {
            Cambio::Dword { def, .. } => def.map(|d| d.to_string()),
            Cambio::Texto { def, .. } => def.map(|d| d.to_string()),
            Cambio::Servicio { def, .. } => Some(def.to_string()),
            Cambio::Plan { .. } => Some(PLAN_EQUILIBRADO.into()),
            Cambio::Hibernacion { activar } => Some(if *activar { "0".into() } else { "1".into() }),
            Cambio::Clave { .. } => None,
            Cambio::Powercfg { def, .. } => Some(def.to_string()),
        }
    }

    pub fn clave_servicio(&self) -> Option<&'static str> {
        if let Cambio::Servicio { nombre, .. } = self { Some(nombre) } else { None }
    }
}

// ---------------- Lectura ----------------

/// Lee el valor actual. `servicios` trae los tipos de inicio leídos en bloque.
pub fn leer(c: &Cambio, servicios: &HashMap<String, String>) -> Option<String> {
    match c {
        Cambio::Dword { clave, nombre, .. } => {
            let s = ejecutar("reg", &["query", clave, "/v", nombre]);
            if s.ok { parse_reg(&s.texto, nombre, "REG_DWORD").and_then(|h| hex_a_dec(&h)) } else { None }
        }
        Cambio::Texto { clave, nombre, .. } => {
            let s = ejecutar("reg", &["query", clave, "/v", nombre]);
            if s.ok { parse_reg(&s.texto, nombre, "REG_SZ") } else { None }
        }
        Cambio::Servicio { nombre, .. } => servicios.get(&nombre.to_lowercase()).cloned(),
        Cambio::Plan { .. } => extraer_guid(&ejecutar("powercfg", &["/getactivescheme"]).texto),
        Cambio::Hibernacion { .. } => {
            let s = ejecutar("reg", &["query", r"HKLM\SYSTEM\CurrentControlSet\Control\Power", "/v", "HibernateEnabled"]);
            parse_reg(&s.texto, "HibernateEnabled", "REG_DWORD").and_then(|h| hex_a_dec(&h))
        }
        Cambio::Clave { clave } => {
            if ejecutar("reg", &["query", clave, "/ve"]).ok { Some("existe".into()) } else { None }
        }
        Cambio::Powercfg { sub, ajuste, .. } => {
            let s = ejecutar("powercfg", &["/q", "SCHEME_CURRENT", sub, ajuste]);
            indice_ac(&s.texto).map(|v| v.to_string())
        }
    }
}

/// En `powercfg /q` las dos últimas líneas que acaban en 0x######## son el índice actual
/// con corriente alterna y con batería (en cualquier idioma). Se devuelve el de corriente alterna.
pub fn indice_ac(salida: &str) -> Option<u32> {
    let v: Vec<u32> = salida
        .lines()
        .filter_map(|l| l.trim().rsplit_once("0x").and_then(|(_, h)| u32::from_str_radix(h.trim(), 16).ok()))
        .collect();
    if v.len() >= 2 { Some(v[v.len() - 2]) } else { None }
}

/// Lee de una vez el tipo de inicio de varios servicios (una sola llamada a PowerShell).
pub fn leer_servicios(nombres: &[&str]) -> HashMap<String, String> {
    if nombres.is_empty() {
        return HashMap::new();
    }
    let lista = nombres.iter().map(|n| format!("'{n}'")).collect::<Vec<_>>().join(",");
    let s = powershell(&format!(
        "foreach($n in @({lista})){{$s=Get-Service -Name $n -ErrorAction SilentlyContinue; if($s){{$n+'='+$s.StartType}}}}"
    ));
    crate::sistema::parsear_pares(&s.texto).into_iter().map(|(k, v)| (k.to_lowercase(), v)).collect()
}

/// Busca en la salida de `reg query` la línea "  Nombre  TIPO  valor" y devuelve el valor.
pub fn parse_reg(salida: &str, nombre: &str, tipo: &str) -> Option<String> {
    for l in salida.lines() {
        let t = l.trim_start();
        let Some(resto) = t.strip_prefix(nombre) else { continue };
        if !resto.starts_with([' ', '\t']) {
            continue;
        }
        let resto = resto.trim_start();
        let Some(valor) = resto.strip_prefix(tipo) else { continue };
        return Some(valor.trim().to_string());
    }
    None
}

fn hex_a_dec(h: &str) -> Option<String> {
    u32::from_str_radix(h.trim_start_matches("0x"), 16).ok().map(|v| v.to_string())
}

pub fn extraer_guid(texto: &str) -> Option<String> {
    texto
        .split(|c: char| !(c.is_ascii_hexdigit() || c == '-'))
        .find(|t| {
            let g: Vec<&str> = t.split('-').collect();
            g.len() == 5 && [8, 4, 4, 4, 12].iter().zip(&g).all(|(n, p)| p.len() == *n)
        })
        .map(|s| s.to_lowercase())
}

// ---------------- Escritura ----------------

/// Escribe `Some(valor)` o deja el cambio como "no existe" con `None`.
pub fn escribir(c: &Cambio, valor: Option<&str>) -> Result<(), String> {
    let s = match (c, valor) {
        (Cambio::Dword { clave, nombre, .. }, Some(v)) => {
            ejecutar("reg", &["add", clave, "/v", nombre, "/t", "REG_DWORD", "/d", v, "/f"])
        }
        (Cambio::Texto { clave, nombre, .. }, Some(v)) => {
            ejecutar("reg", &["add", clave, "/v", nombre, "/t", "REG_SZ", "/d", v, "/f"])
        }
        (Cambio::Dword { clave, nombre, .. } | Cambio::Texto { clave, nombre, .. }, None) => {
            let s = ejecutar("reg", &["delete", clave, "/v", nombre, "/f"]);
            // Si el valor ya no existía, no es un error.
            if !s.ok && ejecutar("reg", &["query", clave, "/v", nombre]).ok { s } else { return Ok(()) }
        }
        (Cambio::Servicio { nombre, .. }, Some(v)) => {
            let parar = if v.eq_ignore_ascii_case("Disabled") {
                format!("; Stop-Service -Name '{nombre}' -Force -ErrorAction SilentlyContinue")
            } else {
                String::new()
            };
            powershell(&format!("Set-Service -Name '{nombre}' -StartupType {v} -ErrorAction Stop{parar}"))
        }
        (Cambio::Plan { .. }, Some(g)) => ejecutar("powercfg", &["/setactive", g]),
        (Cambio::Hibernacion { .. }, Some(v)) => {
            ejecutar("powercfg", &["/h", if v == "0" { "off" } else { "on" }])
        }
        (Cambio::Clave { clave }, Some(_)) => ejecutar("reg", &["add", clave, "/ve", "/d", "", "/f"]),
        (Cambio::Powercfg { sub, ajuste, .. }, Some(v)) => {
            let s = ejecutar("powercfg", &["/setacvalueindex", "SCHEME_CURRENT", sub, ajuste, v]);
            if !s.ok {
                return Err(s.texto.trim().to_string());
            }
            ejecutar("powercfg", &["/setactive", "SCHEME_CURRENT"])
        }
        (Cambio::Clave { clave }, None) => {
            if !ejecutar("reg", &["query", clave]).ok {
                return Ok(());
            }
            ejecutar("reg", &["delete", clave, "/f"])
        }
        (_, None) => return Ok(()),
    };
    if s.ok { Ok(()) } else { Err(s.texto.trim().to_string()) }
}

// ---------------- Diario ----------------

pub const NADA: &str = "<no existía>";

pub fn ruta_diario() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into());
    let dir = PathBuf::from(base).join("TitanOptimizer");
    let _ = std::fs::create_dir_all(&dir);
    dir.join("cambios.log")
}

/// Línea del diario: id \t índice del cambio \t valor anterior
pub fn anotar(id: &str, indice: usize, anterior: Option<&str>) -> Result<(), String> {
    let mut f = OpenOptions::new().create(true).append(true).open(ruta_diario()).map_err(|e| e.to_string())?;
    writeln!(f, "{id}\t{indice}\t{}", anterior.unwrap_or(NADA)).map_err(|e| e.to_string())
}

/// Valor ANTERIOR al primer cambio registrado de cada (id, índice).
pub fn interpretar_diario(contenido: &str) -> HashMap<(String, usize), Option<String>> {
    let mut m = HashMap::new();
    for l in contenido.lines() {
        let partes: Vec<&str> = l.splitn(3, '\t').collect();
        if partes.len() != 3 {
            continue;
        }
        let Ok(i) = partes[1].parse::<usize>() else { continue };
        let ant = if partes[2] == NADA { None } else { Some(partes[2].to_string()) };
        m.entry((partes[0].to_string(), i)).or_insert(ant);
    }
    m
}

pub fn leer_diario() -> HashMap<(String, usize), Option<String>> {
    std::fs::read_to_string(ruta_diario()).map(|c| interpretar_diario(&c)).unwrap_or_default()
}

/// Borra del diario las líneas de un ajuste ya revertido.
pub fn olvidar(id: &str) {
    let ruta = ruta_diario();
    if let Ok(c) = std::fs::read_to_string(&ruta) {
        let resto: String = c
            .lines()
            .filter(|l| l.split('\t').next() != Some(id))
            .map(|l| format!("{l}\n"))
            .collect();
        let _ = std::fs::write(ruta, resto);
    }
}

// ---------- Cola de cambios pendientes ----------

/// Lo que se quiere hacer con un ajuste cuando se pulse "Aplicar cambios".
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pendiente {
    /// Activar (true) o revertir (false) un ajuste.
    Ajuste(bool),
    /// Tipo de inicio de un servicio; None = valor predeterminado de Windows.
    Servicio(Option<&'static str>),
}

/// Los interruptores no tocan el sistema: acumulan aquí lo pendiente y se aplica en lote.
#[derive(Default, Debug)]
pub struct Cola {
    pendientes: std::collections::BTreeMap<&'static str, Pendiente>,
}

impl Cola {
    /// Añade o sustituye el cambio de un ajuste. Si `ya_es_asi` (el sistema ya está como se pide),
    /// se quita de la cola: volver a pulsar un interruptor cancela el cambio.
    pub fn poner(&mut self, id: &'static str, p: Pendiente, ya_es_asi: bool) {
        if ya_es_asi {
            self.pendientes.remove(id);
        } else {
            self.pendientes.insert(id, p);
        }
    }
    pub fn get(&self, id: &str) -> Option<Pendiente> {
        self.pendientes.get(id).copied()
    }
    pub fn len(&self) -> usize {
        self.pendientes.len()
    }
    pub fn is_empty(&self) -> bool {
        self.pendientes.is_empty()
    }
    pub fn descartar(&mut self) {
        self.pendientes.clear();
    }
    /// Saca todo lo pendiente, en orden estable, para aplicarlo.
    pub fn tomar(&mut self) -> Vec<(&'static str, Pendiente)> {
        std::mem::take(&mut self.pendientes).into_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lee_dword_y_texto() {
        let s = "\r\nHKEY_CURRENT_USER\\Control Panel\\Mouse\r\n    MouseSpeed    REG_SZ    1\r\n    MouseSpeedX    REG_DWORD    0x10\r\n    Vacio    REG_SZ    \r\n";
        assert_eq!(parse_reg(s, "MouseSpeed", "REG_SZ").as_deref(), Some("1"));
        assert_eq!(parse_reg(s, "MouseSpeedX", "REG_DWORD").and_then(|h| hex_a_dec(&h)).as_deref(), Some("16"));
        assert_eq!(parse_reg(s, "Vacio", "REG_SZ").as_deref(), Some(""));
        assert_eq!(parse_reg(s, "Otro", "REG_SZ"), None);
    }

    #[test]
    fn indice_powercfg_en_espanol() {
        let s = "    Índice de configuración posible: 002\n      Nombre descriptivo de configuración posible: Máximo ahorro de energía\n    Índice de configuración de corriente alterna actual: 0x00000000\n    Índice de configuración de corriente continua actual: 0x00000002\n";
        assert_eq!(indice_ac(s), Some(0));
        assert_eq!(indice_ac("nada"), None);
    }

    #[test]
    fn dword_grande() {
        assert_eq!(hex_a_dec("0xffffffff").as_deref(), Some("4294967295"));
    }

    #[test]
    fn guid_en_espanol() {
        let s = "GUID de plan de energía: 8C5E7FDA-E8BF-4A96-9A85-A6E23A8C635C  (Alto rendimiento)";
        assert_eq!(extraer_guid(s).as_deref(), Some(PLAN_ALTO));
    }

    #[test]
    fn diario_conserva_el_primer_valor() {
        let c = "modo-juego\t0\t<no existía>\nmodo-juego\t0\t1\nplan\t0\tabc\n";
        let d = interpretar_diario(c);
        assert_eq!(d[&("modo-juego".to_string(), 0)], None);
        assert_eq!(d[&("plan".to_string(), 0)].as_deref(), Some("abc"));
    }

    #[test]
    fn cola_acumula_y_cancela() {
        let mut c = Cola::default();
        c.poner("a", Pendiente::Ajuste(true), false);
        c.poner("b", Pendiente::Servicio(Some("Disabled")), false);
        assert_eq!(c.len(), 2);
        // Volver a dejarlo como está en el sistema lo quita de la cola.
        c.poner("a", Pendiente::Ajuste(false), true);
        assert_eq!(c.get("a"), None);
        assert_eq!(c.get("b"), Some(Pendiente::Servicio(Some("Disabled"))));
        let lote = c.tomar();
        assert_eq!(lote, vec![("b", Pendiente::Servicio(Some("Disabled")))]);
        assert!(c.is_empty());
    }

    #[test]
    fn cola_descartar() {
        let mut c = Cola::default();
        c.poner("x", Pendiente::Ajuste(true), false);
        c.descartar();
        assert_eq!(c.len(), 0);
    }

    #[test]
    fn descripcion_tecnica() {
        let d = Cambio::Dword { clave: r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager", nombre: "DisableWpbtExecution", valor: 1, def: None };
        assert_eq!(d.tecnico(), "HKLM · DisableWpbtExecution = 1");
        assert!(d.ruta().ends_with(r"Session Manager\DisableWpbtExecution = 1 (REG_DWORD)"));
        let p = Cambio::Powercfg { sub: "SUB_PROCESSOR", ajuste: "0cc5b647-c1df-4637-891a-dec35c318583", valor: 100, def: 10 };
        assert_eq!(p.tecnico(), "powercfg SUB_PROCESSOR 0cc5b647… = 100");
        let s = Cambio::Servicio { nombre: "DiagTrack", inicio: "Disabled", def: "Automatic" };
        assert_eq!(s.tecnico(), "svc · DiagTrack → Disabled");
    }
}
