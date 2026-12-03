//! Preferencias de la app (idioma, tema, color, actualizaciones…), guardadas en
//! %LOCALAPPDATA%\TitanOptimizer\config.txt como líneas «clave=valor».

use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PreferenciasMonitor {
    /// 0: compacto, 1: normal, 2: grande.
    pub tamano: usize,
    /// Opacidad del fondo, no del texto.
    pub opacidad: u8,
    pub encima: bool,
    pub mostrar_fps: bool,
}

impl Default for PreferenciasMonitor {
    fn default() -> Self {
        Self { tamano: 1, opacidad: 92, encima: true, mostrar_fps: true }
    }
}

impl PreferenciasMonitor {
    pub fn medidas(self, fps: bool) -> ([f32; 2], f32) {
        let (w, h, fuente) = match self.tamano {
            0 => (286.0, 30.0, 12.0),
            2 => (405.0, 48.0, 16.0),
            _ => (318.0, 36.0, 13.0),
        };
        ([w + if fps { 132.0 } else { 0.0 }, h], fuente)
    }

    pub fn alpha(self) -> u8 {
        ((u16::from(self.opacidad.clamp(55, 100)) * 255 + 50) / 100) as u8
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub idioma: usize,
    pub tema: usize,
    pub acento: usize,
    pub acento_personalizado: Option<[u8; 3]>,
    pub monitor: PreferenciasMonitor,
    pub buscar_actualizaciones: bool,
    pub punto_restauracion: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config { idioma: 0, tema: 0, acento: 0, acento_personalizado: None, monitor: PreferenciasMonitor::default(), buscar_actualizaciones: true, punto_restauracion: true }
    }
}

fn ruta() -> PathBuf {
    crate::motor::ruta_diario().with_file_name("config.txt")
}

pub fn interpretar(t: &str) -> Config {
    let mut c = Config::default();
    for l in t.lines() {
        let Some((k, v)) = l.split_once('=') else { continue };
        let (k, v) = (k.trim(), v.trim());
        let n = v.parse::<usize>().unwrap_or(0);
        match k {
            "idioma" => c.idioma = n,
            "tema" => c.tema = n,
            "acento" => c.acento = n,
            "acento_personalizado" => {
                let rgb = v.strip_prefix('#').unwrap_or(v);
                c.acento_personalizado = (rgb.len() == 6 && rgb.bytes().all(|digit| digit.is_ascii_hexdigit())).then(|| u32::from_str_radix(rgb, 16).ok()).flatten()
                    .map(|n| { let [_, r, g, b] = n.to_be_bytes(); [r, g, b] });
            }
            "monitor_tamano" => if let Ok(n) = v.parse::<usize>() { c.monitor.tamano = n.min(2); },
            "monitor_opacidad" => if let Ok(n) = v.parse::<u16>() { c.monitor.opacidad = n.clamp(55, 100) as u8; },
            "monitor_encima" => if matches!(v, "0" | "1") { c.monitor.encima = v == "1"; },
            "monitor_fps" => if matches!(v, "0" | "1") { c.monitor.mostrar_fps = v == "1"; },
            "buscar_actualizaciones" => c.buscar_actualizaciones = v == "1",
            "punto_restauracion" => c.punto_restauracion = v == "1",
            _ => {}
        }
    }
    c
}

pub fn serializar(c: &Config) -> String {
    let b = |x: bool| if x { "1" } else { "0" };
    let mut texto = format!(
        "idioma={}\ntema={}\nacento={}\nbuscar_actualizaciones={}\npunto_restauracion={}\n",
        c.idioma,
        c.tema,
        c.acento,
        b(c.buscar_actualizaciones),
        b(c.punto_restauracion)
    );
    if let Some([r, g, b]) = c.acento_personalizado {
        texto.push_str(&format!("acento_personalizado=#{r:02X}{g:02X}{b:02X}\n"));
    }
    texto.push_str(&format!(
        "monitor_tamano={}\nmonitor_opacidad={}\nmonitor_encima={}\nmonitor_fps={}\n",
        c.monitor.tamano, c.monitor.opacidad, b(c.monitor.encima), b(c.monitor.mostrar_fps)
    ));
    texto
}

/// Valores de la primera vez. Dentro de NexWin11-OS arranca con su tema y su acento.
pub fn inicial(en_nexwin: bool) -> Config {
    if en_nexwin {
        Config { tema: crate::tema::TEMA_NEXWIN, acento: crate::tema::ACENTO_NEXWIN, ..Config::default() }
    } else {
        Config::default()
    }
}

/// ¿Se ejecuta dentro de NexWin11-OS? La ISO instala su suite en esta carpeta.
pub fn en_nexwin() -> bool {
    std::path::Path::new(r"C:\Program Files\NexWinSuite").is_dir()
}

pub fn cargar() -> Config {
    match std::fs::read_to_string(ruta()) {
        Ok(t) => interpretar(&t),
        Err(_) => inicial(en_nexwin()),
    }
}

pub fn guardar(c: &Config) {
    let r = ruta();
    if let Some(p) = r.parent() {
        let _ = std::fs::create_dir_all(p);
    }
    let _ = std::fs::write(r, serializar(c));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ida_y_vuelta() {
        let c = Config { idioma: 2, tema: 1, acento: 4, acento_personalizado: Some([28, 135, 214]), monitor: PreferenciasMonitor::default(), buscar_actualizaciones: false, punto_restauracion: true };
        assert_eq!(interpretar(&serializar(&c)), c);
        assert_eq!(interpretar("basura\nidioma=x"), Config::default());
        assert_eq!(interpretar("acento_personalizado=#nothex"), Config::default());
        assert_eq!(interpretar("tema=5").tema, crate::tema::TEMA_CLARO);
        assert_eq!(interpretar("tema=6").tema, crate::tema::TEMA_WINDOWS);
    }

    #[test]
    fn preferencias_monitor_persisten_y_limitan_valores() {
        let c = interpretar("monitor_tamano=2\nmonitor_opacidad=61\nmonitor_encima=0\nmonitor_fps=0");
        assert_eq!(interpretar(&serializar(&c)), c);
        assert_eq!(c.monitor, PreferenciasMonitor { tamano: 2, opacidad: 61, encima: false, mostrar_fps: false });
        assert_eq!(interpretar("monitor_tamano=99\nmonitor_opacidad=0").monitor.tamano, 2);
        assert_eq!(interpretar("monitor_opacidad=0").monitor.opacidad, 55);
        assert_eq!(interpretar("monitor_opacidad=999").monitor.opacidad, 100);
        assert_eq!(interpretar("monitor_fps=?").monitor, PreferenciasMonitor::default());
        assert_eq!(PreferenciasMonitor { opacidad: 100, ..PreferenciasMonitor::default() }.alpha(), 255);
        let (sin_fps, _) = c.monitor.medidas(false);
        let (con_fps, _) = c.monitor.medidas(true);
        assert!(con_fps[0] > sin_fps[0]);
    }

    #[test]
    fn en_nexwin_empieza_con_su_tema() {
        let c = inicial(true);
        assert_eq!((c.tema, c.acento), (crate::tema::TEMA_NEXWIN, crate::tema::ACENTO_NEXWIN));
        assert_eq!(crate::tema::TEMAS[c.tema].nombre, "NexWin");
        assert_eq!(crate::tema::ACENTOS[c.acento].0, "NexWin");
        assert_eq!(inicial(false), Config::default());
    }
}
