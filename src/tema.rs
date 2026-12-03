//! Aspecto visual: colores, fuentes (Inter + iconos Phosphor) y componentes reutilizables.
//! Fuentes: Inter (licencia OFL) y Phosphor Icons (licencia MIT), en assets/fuentes.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Frame, Mesh, Pos2,
    RichText, Sense, Shadow, Shape, Stroke, Vec2,
};
use std::sync::Arc;

// ---------- Colores ----------
// El fondo y el acento dependen del tema elegido en Configuración; los colores de estado son fijos.
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering::Relaxed};
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub struct Paleta {
    /// Nombre en español (se traduce con i18n::t al mostrarlo).
    pub nombre: &'static str,
    pub fondo: Color32,
    pub lateral: Color32,
    pub tarjeta: Color32,
    pub tarjeta_alta: Color32,
    pub borde: Color32,
    pub texto: Color32,
    pub suave: Color32,
    pub tenue: Color32,
    pub apagado: Color32,
    pub consola: Color32,
}

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

/// Posición del tema NexWin (identidad de NexWin11-OS, la misma que `nexui`).
pub const TEMA_NEXWIN: usize = 4;
/// Posición del acento violeta NexWin.
pub const ACENTO_NEXWIN: usize = 6;

pub const TEMA_CLARO: usize = 5;
pub const TEMA_WINDOWS: usize = 6;

pub const TEMAS: [Paleta; 6] = [
    Paleta { nombre: "Medianoche", fondo: rgb(9, 12, 19), lateral: rgb(12, 16, 25), tarjeta: rgb(17, 22, 33), tarjeta_alta: rgb(22, 29, 43),
        borde: rgb(30, 38, 54), texto: rgb(229, 233, 240), suave: rgb(136, 146, 166), tenue: rgb(88, 98, 118), apagado: rgb(45, 53, 70), consola: rgb(8, 10, 16) },
    Paleta { nombre: "OLED negro", fondo: rgb(0, 0, 0), lateral: rgb(6, 6, 8), tarjeta: rgb(12, 12, 15), tarjeta_alta: rgb(18, 18, 22),
        borde: rgb(32, 32, 38), texto: rgb(236, 236, 240), suave: rgb(140, 140, 150), tenue: rgb(92, 92, 102), apagado: rgb(44, 44, 52), consola: rgb(0, 0, 0) },
    Paleta { nombre: "Grafito", fondo: rgb(20, 21, 24), lateral: rgb(25, 26, 30), tarjeta: rgb(32, 34, 39), tarjeta_alta: rgb(39, 41, 47),
        borde: rgb(52, 55, 62), texto: rgb(232, 232, 236), suave: rgb(150, 152, 160), tenue: rgb(104, 106, 114), apagado: rgb(60, 63, 70), consola: rgb(14, 15, 17) },
    Paleta { nombre: "Bosque", fondo: rgb(8, 15, 13), lateral: rgb(11, 20, 17), tarjeta: rgb(16, 27, 23), tarjeta_alta: rgb(21, 35, 30),
        borde: rgb(30, 48, 41), texto: rgb(226, 236, 231), suave: rgb(134, 156, 146), tenue: rgb(86, 108, 98), apagado: rgb(42, 60, 53), consola: rgb(6, 11, 9) },
    // Colores de nexui (NexWin11-OS): azul noche + violeta→cian.
    Paleta { nombre: "NexWin", fondo: rgb(0x0B, 0x11, 0x20), lateral: rgb(0x0D, 0x14, 0x25), tarjeta: rgb(0x11, 0x18, 0x27), tarjeta_alta: rgb(0x0F, 0x17, 0x2A),
        borde: rgb(0x1E, 0x29, 0x3B), texto: rgb(0xE2, 0xE8, 0xF0), suave: rgb(0x94, 0xA3, 0xB8), tenue: rgb(0x64, 0x74, 0x8B), apagado: rgb(0x1E, 0x29, 0x3B), consola: rgb(0x0A, 0x0F, 0x1C) },
    Paleta { nombre: "Claro", fondo: rgb(242, 245, 251), lateral: rgb(232, 237, 247), tarjeta: rgb(253, 254, 255), tarjeta_alta: rgb(237, 242, 250),
        borde: rgb(191, 203, 222), texto: rgb(19, 32, 54), suave: rgb(60, 75, 100), tenue: rgb(74, 91, 119), apagado: rgb(168, 183, 205), consola: rgb(233, 239, 248) },
];

pub const ACENTOS: [(&str, Color32); 7] = [
    ("Azul", rgb(59, 130, 246)),
    ("Violeta", rgb(139, 92, 246)),
    ("Cian", rgb(6, 182, 212)),
    ("Verde", rgb(16, 185, 129)),
    ("Rosa", rgb(236, 72, 153)),
    ("Naranja", rgb(249, 115, 22)),
    ("NexWin", rgb(0x7C, 0x5C, 0xFF)),
];

/// Cian de NexWin, final del degradado.
pub const CIAN_NEXWIN: Color32 = rgb(0x22, 0xD3, 0xEE);

static TEMA: AtomicUsize = AtomicUsize::new(0);
static ACENTO_ELEGIDO: AtomicUsize = AtomicUsize::new(0);
static ACENTO_RGB: AtomicU32 = AtomicU32::new(u32::MAX);
static WINDOWS_CLARO: AtomicBool = AtomicBool::new(false);
static ULTIMA_LECTURA: Mutex<Option<Instant>> = Mutex::new(None);

pub fn elegir_tema(i: usize) {
    let i = if i <= TEMA_WINDOWS { i } else { 0 };
    if TEMA.swap(i, Relaxed) != i && i == TEMA_WINDOWS {
        WINDOWS_CLARO.store(leer_windows().unwrap_or(false), Relaxed);
        if let Ok(mut ultima) = ULTIMA_LECTURA.lock() {
            *ultima = Some(Instant::now());
        }
    }
}

pub fn elegir_personalizado(rgb: Option<[u8; 3]>) {
    ACENTO_RGB.store(rgb.map(|[r, g, b]| u32::from_be_bytes([0, r, g, b])).unwrap_or(u32::MAX), Relaxed);
}

pub fn sigue_windows() -> bool { TEMA.load(Relaxed) == TEMA_WINDOWS }

pub fn es_claro() -> bool {
    TEMA.load(Relaxed) == TEMA_CLARO || (sigue_windows() && WINDOWS_CLARO.load(Relaxed))
}

/// Solo consulta la preferencia del usuario. No abre la clave para escritura.
#[cfg(windows)]
fn leer_windows() -> Option<bool> {
    use std::ffi::c_void;
    #[link(name = "Advapi32")]
    extern "system" {
        fn RegGetValueW(hkey: isize, subclave: *const u16, nombre: *const u16, flags: u32,
            tipo: *mut u32, datos: *mut c_void, tamano: *mut u32) -> i32;
    }
    const HKCU: isize = 0x80000001_u32 as i32 as isize;
    const DWORD: u32 = 0x10;
    let utf16 = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<_>>();
    let subclave = utf16(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
    let nombre = utf16("AppsUseLightTheme");
    let mut valor = 0_u32;
    let mut tamano = 4_u32;
    // RegGetValueW valida el tipo y escribe como máximo el tamaño indicado.
    let codigo = unsafe {
        RegGetValueW(HKCU, subclave.as_ptr(), nombre.as_ptr(), DWORD, std::ptr::null_mut(),
            (&mut valor as *mut u32).cast::<c_void>(), &mut tamano)
    };
    (codigo == 0 && tamano == 4).then_some(valor != 0)
}
#[cfg(not(windows))]
fn leer_windows() -> Option<bool> { None }

/// Refleja cambios de Windows mientras la app sigue abierta, sin bloquear ni lanzar procesos.
pub fn sincronizar_windows(ctx: &egui::Context) {
    if !sigue_windows() { return; }
    let intervalo = Duration::from_secs(2);
    ctx.request_repaint_after(intervalo);
    let Ok(mut ultima) = ULTIMA_LECTURA.lock() else { return; };
    let ahora = Instant::now();
    if ultima.is_some_and(|t| ahora.duration_since(t) < intervalo) { return; }
    *ultima = Some(ahora);
    drop(ultima);
    if let Some(claro) = leer_windows() {
        if WINDOWS_CLARO.swap(claro, Relaxed) != claro { aplicar_visuales(ctx); }
    }
}
pub fn elegir_acento(i: usize) {
    ACENTO_ELEGIDO.store(i.min(ACENTOS.len() - 1), Relaxed);
}
fn p() -> &'static Paleta {
    let i = TEMA.load(Relaxed);
    &TEMAS[if i == TEMA_WINDOWS { if es_claro() { TEMA_CLARO } else { 0 } } else { i }]
}
/// ¿Está activo el tema NexWin? Cambia anillos, barras y la ventana (sin marco, barra de título propia).
pub fn es_nexwin() -> bool {
    TEMA.load(Relaxed) == TEMA_NEXWIN
}

/// Color de carga al estilo NexWin: violeta→cian, ámbar desde 75 % y rojo desde 90 %.
pub fn color_carga(pct: f32) -> Color32 {
    if pct >= 90.0 {
        ROJO
    } else if pct >= 75.0 {
        AMBAR
    } else {
        lerp_color(ACENTOS[ACENTO_NEXWIN].1, CIAN_NEXWIN, (pct / 75.0).clamp(0.0, 1.0))
    }
}
pub fn c_fondo() -> Color32 { p().fondo }
pub fn c_lateral() -> Color32 { p().lateral }
pub fn c_tarjeta() -> Color32 { p().tarjeta }
pub fn c_tarjeta_alta() -> Color32 { p().tarjeta_alta }
pub fn c_borde() -> Color32 { p().borde }
pub fn c_texto() -> Color32 { p().texto }
pub fn c_suave() -> Color32 { p().suave }
pub fn c_tenue() -> Color32 { p().tenue }
pub fn c_apagado() -> Color32 { p().apagado }
pub fn c_consola() -> Color32 { p().consola }
pub fn c_acento() -> Color32 {
    let valor = ACENTO_RGB.load(Relaxed);
    if valor == u32::MAX {
        let color = ACENTOS[ACENTO_ELEGIDO.load(Relaxed).min(ACENTOS.len() - 1)].1;
        if es_claro() { acento_legible(color, c_lateral(), true) } else { color }
    } else {
        let [_, r, g, b] = valor.to_be_bytes();
        acento_legible(rgb(r, g, b), if es_claro() { c_lateral() } else { c_tarjeta_alta() }, es_claro())
    }
}
fn luminancia(color: Color32) -> f32 {
    let lineal = |v: u8| {
        let v = f32::from(v) / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * lineal(color.r()) + 0.7152 * lineal(color.g()) + 0.0722 * lineal(color.b())
}
fn contraste(a: Color32, b: Color32) -> f32 {
    let (a, b) = (luminancia(a), luminancia(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}
fn acento_legible(color: Color32, fondo: Color32, claro: bool) -> Color32 {
    let extremo = if claro { Color32::BLACK } else { Color32::WHITE };
    for paso in 0..=20 {
        let tono = lerp_color(color, extremo, paso as f32 / 20.0);
        if contraste(tono, fondo) >= 4.5 { return tono; }
    }
    extremo
}
fn tinta_acento(color: Color32) -> Color32 {
    if contraste(color, Color32::WHITE) >= contraste(color, Color32::BLACK) { Color32::WHITE } else { Color32::BLACK }
}
/// Fondo de una tarjeta activa o seleccionada: la tarjeta teñida con el acento.
pub fn c_resaltado() -> Color32 {
    let (a, t) = (c_acento(), c_tarjeta());
    let m = |x: u8, y: u8| ((x as u16 * 82 + y as u16 * 18) / 100) as u8;
    Color32::from_rgb(m(t.r(), a.r()), m(t.g(), a.g()), m(t.b(), a.b()))
}

#[cfg(test)]
mod pruebas_apariencia {
    use super::*;
    #[test]
    fn acento_y_tinta_contraste_en_paletas() {
        for (fondo, claro) in [(TEMAS[TEMA_CLARO].lateral, true), (TEMAS[0].tarjeta_alta, false)] {
            for color in [Color32::WHITE, Color32::BLACK, rgb(255, 247, 0), rgb(0, 100, 177)] {
                let color = acento_legible(color, fondo, claro);
                assert!(contraste(color, fondo) >= 4.5);
                assert!(contraste(color, tinta_acento(color)) >= 4.5);
            }
        }
    }
}

pub const VIOLETA: Color32 = Color32::from_rgb(139, 92, 246);
pub const CIAN: Color32 = Color32::from_rgb(34, 211, 238);
pub const ROSA: Color32 = Color32::from_rgb(236, 72, 153);
pub const VERDE: Color32 = Color32::from_rgb(16, 185, 129);
pub const AMBAR: Color32 = Color32::from_rgb(245, 158, 11);
pub const ROJO: Color32 = Color32::from_rgb(239, 68, 68);

// ---------- Iconos (códigos de Phosphor, copiados de egui-phosphor 0.14) ----------
pub mod icono {
    pub const GAUGE: &str = "\u{E628}";
    pub const SHIELD_CHECK: &str = "\u{E40C}";
    pub const LIGHTNING: &str = "\u{E2DE}";
    pub const GAME_CONTROLLER: &str = "\u{E26E}";
    pub const GEAR_SIX: &str = "\u{E272}";
    pub const LAYOUT: &str = "\u{E6D6}";
    pub const GLOBE: &str = "\u{E288}";
    pub const BROOM: &str = "\u{EC54}";
    pub const ROCKET_LAUNCH: &str = "\u{E3FE}";
    pub const PACKAGE: &str = "\u{E390}";
    pub const INFO: &str = "\u{E2CE}";
    pub const SLIDERS: &str = "\u{E434}";
    pub const CPU: &str = "\u{E610}";
    pub const MEMORY: &str = "\u{E9C4}";
    pub const HARD_DRIVES: &str = "\u{E2A0}";
    pub const HARD_DRIVE: &str = "\u{E29E}";
    pub const CHECK_CIRCLE: &str = "\u{E184}";
    pub const WARNING: &str = "\u{E4E0}";
    pub const DESHACER: &str = "\u{E038}";
    pub const BUSCAR: &str = "\u{E30C}";
    pub const FILE_HTML: &str = "\u{EB38}";
    pub const TRASH: &str = "\u{E4A6}";
    pub const SPARKLE: &str = "\u{E6A2}";
    pub const LOCK_KEY: &str = "\u{E2FE}";
    pub const REFRESCAR: &str = "\u{E094}";
    pub const GRAPHICS_CARD: &str = "\u{E612}";
    pub const POWER: &str = "\u{E3DA}";
    pub const STACK: &str = "\u{E466}";
    pub const DESCARGA: &str = "\u{E20C}";
    pub const TIENDA: &str = "\u{E470}";
    pub const ACTUALIZAR: &str = "\u{E030}";
    pub const CODIGO: &str = "\u{E1BC}";
    pub const ARCHIVO_ZIP: &str = "\u{E958}";
    pub const CORAZON: &str = "\u{E2A8}";
    pub const GITHUB: &str = "\u{E576}";
    pub const CARPETA: &str = "\u{E256}";
    pub const CARPETA_MAS: &str = "\u{E258}";
    pub const CERRAR: &str = "\u{E4F6}";
    pub const APLAUSO: &str = "\u{E6A0}";
    pub const WINDOWS: &str = "\u{E692}";
    pub const APP_WINDOW: &str = "\u{E5DA}";
    pub const USUARIO: &str = "\u{E4C4}";
    pub const TREND_UP: &str = "\u{E4AE}";
    pub const LISTA: &str = "\u{EADC}";
    pub const WRENCH: &str = "\u{E5D4}";
    pub const FIRST_AID: &str = "\u{E56E}";
    pub const TERMINAL: &str = "\u{EAE8}";
    pub const WIFI: &str = "\u{E4EA}";
    pub const HISTORIAL: &str = "\u{E1A0}";
    pub const ESTETOSCOPIO: &str = "\u{E7EA}";
}

const NEGRITA: &str = "negrita";

/// Carga el tipo de letra del sistema adecuado para el idioma activo (no se incluye en el .exe).
fn fuente_cjk(japones: bool) -> Option<FontData> {
    let directorio_windows = std::env::var_os("SystemRoot")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(r"C:\Windows"))
        .join("Fonts");
    let candidatas: &[(&str, u32)] = if japones {
        &[("meiryo.ttc", 0), ("YuGothR.ttc", 0), ("msgothic.ttc", 0)]
    } else {
        &[("msyh.ttc", 0), ("simsun.ttc", 0)]
    };
    let cargar = |ruta: &std::path::Path, indice| {
        let bytes = std::fs::read(ruta).ok()?;
        let mut d = FontData::from_owned(bytes);
        d.index = indice;
        Some(d)
    };
    candidatas.iter().find_map(|(archivo, indice)| cargar(&directorio_windows.join(archivo), *indice))
        .or_else(|| {
            let indice = if japones { 0 } else { 2 };
            [
                "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
                "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
            ]
            .into_iter()
            .find_map(|ruta| cargar(std::path::Path::new(ruta), indice))
        })
}

/// Instala las fuentes. Con `cjk` añade una fuente del sistema para el idioma activo.
pub fn instalar(ctx: &egui::Context, cjk: bool) {
    let mut f = FontDefinitions::default();
    f.font_data.insert("inter".into(), Arc::new(FontData::from_static(include_bytes!("../assets/fuentes/Inter-Regular.ttf"))));
    f.font_data.insert("inter-sb".into(), Arc::new(FontData::from_static(include_bytes!("../assets/fuentes/Inter-SemiBold.ttf"))));
    f.font_data.insert("phosphor".into(), Arc::new(FontData::from_static(include_bytes!("../assets/fuentes/Phosphor-iconos.ttf"))));
    if let Some(p) = f.families.get_mut(&FontFamily::Proportional) {
        // Phosphor va PRIMERO: Inter y las fuentes por defecto de egui usan algunos de los
        // mismos códigos privados (U+E000…) para otros símbolos. Phosphor solo tiene iconos
        // en el área privada, así que no tapa ninguna letra.
        p.insert(0, "inter".into());
        p.insert(0, "phosphor".into());
    }
    if let Some(m) = f.families.get_mut(&FontFamily::Monospace) {
        m.insert(0, "phosphor".into());
    }
    if cjk {
        let japones = crate::i18n::IDIOMAS[crate::i18n::actual()].0 == "ja";
        if let Some(d) = fuente_cjk(japones) {
            f.font_data.insert("cjk".into(), Arc::new(d));
            for fam in [FontFamily::Proportional, FontFamily::Monospace] {
                if let Some(v) = f.families.get_mut(&fam) {
                    v.push("cjk".into());
                }
            }
        }
    }
    let mut negrita = vec!["phosphor".to_string(), "inter-sb".to_string()];
    negrita.extend(f.families.get(&FontFamily::Proportional).cloned().unwrap_or_default());
    f.families.insert(FontFamily::Name(NEGRITA.into()), negrita);
    ctx.set_fonts(f);
    aplicar_visuales(ctx);
}

/// Colores de los controles de egui según el tema y el acento actuales. Se vuelve a llamar al cambiar de tema.
pub fn aplicar_visuales(ctx: &egui::Context) {
    ctx.set_visuals(if es_claro() { egui::Visuals::light() } else { egui::Visuals::dark() });
    ctx.global_style_mut(|s| {
        let v = &mut s.visuals;
        v.panel_fill = c_fondo();
        v.window_fill = c_tarjeta();
        v.window_stroke = Stroke::new(1.0, c_borde());
        v.window_corner_radius = CornerRadius::same(14);
        v.extreme_bg_color = c_consola();
        v.faint_bg_color = c_tarjeta_alta();
        v.selection.bg_fill = if es_claro() { c_resaltado() } else { c_acento().gamma_multiply(0.6) };
        v.selection.stroke = Stroke::new(1.0, c_texto());
        v.override_text_color = Some(c_texto());
        for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
            w.corner_radius = CornerRadius::same(8);
        }
        v.widgets.inactive.weak_bg_fill = c_tarjeta_alta();
        v.widgets.inactive.bg_fill = c_tarjeta_alta();
        v.widgets.inactive.bg_stroke = Stroke::new(1.0, c_borde());
        v.widgets.hovered.weak_bg_fill = c_resaltado();
        v.widgets.hovered.bg_fill = c_resaltado();
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, c_acento().gamma_multiply(0.6));
        v.widgets.active.weak_bg_fill = if es_claro() { c_resaltado() } else { c_acento().gamma_multiply(0.35) };
        if es_claro() {
            v.widgets.active.bg_fill = c_resaltado();
            v.widgets.open.weak_bg_fill = c_resaltado();
            v.widgets.open.bg_fill = c_resaltado();
        }
        s.spacing.item_spacing = Vec2::new(8.0, 6.0);
        s.spacing.button_padding = Vec2::new(14.0, 7.0);
        s.spacing.interact_size.y = 30.0;
    });
}

pub fn negrita(t: impl Into<String>) -> RichText {
    RichText::new(t).family(FontFamily::Name(NEGRITA.into())).color(c_texto())
}

pub fn suave(t: impl Into<String>) -> RichText {
    RichText::new(t).color(c_suave())
}

pub fn fuente_negrita(tam: f32) -> FontId {
    FontId::new(tam, FontFamily::Name(NEGRITA.into()))
}

pub fn tarjeta() -> Frame {
    Frame::new()
        .fill(c_tarjeta())
        .stroke(Stroke::new(1.0, c_borde()))
        .corner_radius(12)
        .inner_margin(16)
        .shadow(Shadow { offset: [0, 4], blur: 18, spread: 0, color: Color32::from_black_alpha(70) })
}

/// Cuadrado redondeado con un icono, como las insignias de las tarjetas.
pub fn insignia(ui: &mut egui::Ui, ico: &str, color: Color32, tam: f32) {
    let (r, _) = ui.allocate_exact_size(Vec2::splat(tam), Sense::hover());
    let p = ui.painter();
    let claro = es_claro();
    let fondo = if claro { lerp_color(c_tarjeta(), color, 0.12) } else { color.gamma_multiply(0.16) };
    let tinta = if claro { acento_legible(color, fondo, true) } else { color };
    p.rect_filled(r, CornerRadius::same((tam * 0.28) as u8), fondo);
    p.text(r.center(), Align2::CENTER_CENTER, ico, FontId::proportional(tam * 0.52), tinta);
}

/// Pastilla de texto (estado, etiqueta). Se dibuja a medida para que no se estire.
pub fn pastilla(ui: &mut egui::Ui, texto: &str, color: Color32) {
    let fuente = FontId::proportional(11.5);
    let galeria = ui.painter().layout_no_wrap(texto.to_string(), fuente, color);
    let tam = galeria.size() + Vec2::new(20.0, 8.0);
    let (r, _) = ui.allocate_exact_size(tam, Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same(20), color.gamma_multiply(0.14));
    p.rect_stroke(r, CornerRadius::same(20), Stroke::new(1.0, color.gamma_multiply(0.35)), egui::StrokeKind::Inside);
    p.galley(r.center() - galeria.size() / 2.0, galeria, color);
}

/// Interruptor animado con sombra en el botón.
pub fn interruptor(ui: &mut egui::Ui, encendido: bool, parcial: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(44.0, 24.0), Sense::click());
    let t = ui.ctx().animate_bool_responsive(resp.id, encendido);
    let color = if parcial { AMBAR } else { c_acento() };
    let fondo = lerp_color(c_apagado(), color, t);
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(12), if resp.hovered() { fondo.gamma_multiply(1.15) } else { fondo });
    let x = egui::lerp((rect.left() + 12.0)..=(rect.right() - 12.0), t);
    let c = Pos2::new(x, rect.center().y);
    p.circle_filled(c + Vec2::new(0.0, 1.5), 9.0, Color32::from_black_alpha(80));
    p.circle_filled(c, 9.0, Color32::WHITE);
    resp
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

pub fn boton_primario(ui: &mut egui::Ui, ico: &str, texto: &str) -> egui::Response {
    let t = if ico.is_empty() { texto.to_string() } else { format!("{ico}  {texto}") };
    ui.add(egui::Button::new(RichText::new(t).color(tinta_acento(c_acento()))).fill(c_acento()).stroke(Stroke::NONE).corner_radius(9))
}

pub fn boton(ui: &mut egui::Ui, ico: &str, texto: &str) -> egui::Response {
    let t = if ico.is_empty() { texto.to_string() } else { format!("{ico}  {texto}") };
    ui.add(egui::Button::new(t).corner_radius(9))
}

/// Anillo de porcentaje con el valor en el centro.
pub fn anillo(ui: &mut egui::Ui, pct: f32, color: Color32, radio: f32, texto: &str) {
    if es_nexwin() {
        return arco_nexwin(ui, pct, radio, texto);
    }
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(radio * 2.0 + 10.0), Sense::hover());
    let c = rect.center();
    let arco = |desde: f32, hasta: f32| -> Vec<Pos2> {
        let pasos = 64;
        (0..=pasos)
            .map(|i| {
                let a = desde + (hasta - desde) * i as f32 / pasos as f32;
                Pos2::new(c.x + radio * a.cos(), c.y + radio * a.sin())
            })
            .collect()
    };
    let inicio = -std::f32::consts::FRAC_PI_2;
    let p = ui.painter();
    p.add(Shape::line(arco(inicio, inicio + std::f32::consts::TAU), Stroke::new(7.0, c_apagado())));
    let f = (pct / 100.0).clamp(0.0, 1.0);
    if f > 0.005 {
        p.add(Shape::line(arco(inicio, inicio + std::f32::consts::TAU * f), Stroke::new(7.0, color)));
    }
    p.text(c, Align2::CENTER_CENTER, texto, fuente_negrita(radio * 0.42), c_texto());
}

/// Medidor de arco abierto (270°) con degradado violeta→cian, como el `gauge` de nexui.
fn arco_nexwin(ui: &mut egui::Ui, pct: f32, radio: f32, texto: &str) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(radio * 2.0 + 10.0), Sense::hover());
    let c = rect.center();
    let grosor = 7.0;
    let punto = |grados: f32| {
        let a = grados.to_radians();
        Pos2::new(c.x + radio * a.sin(), c.y - radio * a.cos())
    };
    let p = ui.painter();
    let tramo = |frac: f32, a: Color32, b: Color32| {
        let n = (60.0 * frac).max(1.0) as usize;
        for i in 0..n {
            let t0 = frac * i as f32 / n as f32;
            let t1 = frac * (i + 1) as f32 / n as f32;
            p.line_segment([punto(225.0 + 270.0 * t0), punto(225.0 + 270.0 * t1)], Stroke::new(grosor, lerp_color(a, b, t1 / frac.max(0.001))));
        }
        p.circle_filled(punto(225.0), grosor / 2.0, a);
        p.circle_filled(punto(225.0 + 270.0 * frac), grosor / 2.0, b);
    };
    tramo(1.0, c_apagado(), c_apagado());
    let f = (pct / 100.0).clamp(0.0, 1.0);
    if f > 0.01 {
        tramo(f, ACENTOS[ACENTO_NEXWIN].1, color_carga(pct));
    }
    p.text(c, Align2::CENTER_CENTER, texto, fuente_negrita(radio * 0.42), c_texto());
}

/// Barra de progreso fina.
pub fn barra(ui: &mut egui::Ui, frac: f32, color: Color32, alto: f32) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), alto), Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same((alto / 2.0) as u8), c_apagado());
    let mut lleno = r;
    lleno.set_width((r.width() * frac.clamp(0.0, 1.0)).max(if frac > 0.0 { alto } else { 0.0 }));
    if es_nexwin() && frac > 0.0 {
        // Degradado violeta→color pedido, de izquierda a derecha.
        let a = ACENTOS[ACENTO_NEXWIN].1;
        // Extremos redondos y el centro como malla con degradado.
        let rr = alto / 2.0;
        p.circle_filled(Pos2::new(lleno.left() + rr, lleno.center().y), rr, a);
        p.circle_filled(Pos2::new(lleno.right() - rr, lleno.center().y), rr, color);
        let lleno = lleno.shrink2(Vec2::new(rr, 0.0));
        let mut m = Mesh::default();
        m.colored_vertex(lleno.left_top(), a);
        m.colored_vertex(lleno.right_top(), color);
        m.colored_vertex(lleno.right_bottom(), color);
        m.colored_vertex(lleno.left_bottom(), a);
        m.add_triangle(0, 1, 2);
        m.add_triangle(0, 2, 3);
        p.add(Shape::mesh(m));
        return;
    }
    p.rect_filled(lleno, CornerRadius::same((alto / 2.0) as u8), color);
}

/// Línea con área degradada debajo (para las gráficas).
pub fn serie(p: &egui::Painter, puntos: &[Pos2], suelo: f32, color: Color32) {
    if puntos.len() < 2 {
        return;
    }
    let mut m = Mesh::default();
    for w in puntos.windows(2) {
        let i = m.vertices.len() as u32;
        m.colored_vertex(w[0], color.gamma_multiply(0.28));
        m.colored_vertex(w[1], color.gamma_multiply(0.28));
        m.colored_vertex(Pos2::new(w[1].x, suelo), color.gamma_multiply(0.0));
        m.colored_vertex(Pos2::new(w[0].x, suelo), color.gamma_multiply(0.0));
        m.add_triangle(i, i + 1, i + 2);
        m.add_triangle(i, i + 2, i + 3);
    }
    p.add(Shape::mesh(m));
    p.add(Shape::line(puntos.to_vec(), Stroke::new(2.2, color)));
}

/// Fila clave · valor alineada a los dos lados.
pub fn fila(ui: &mut egui::Ui, k: &str, v: &str) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::hover());
    let p = ui.painter();
    p.text(Pos2::new(r.left(), r.center().y), Align2::LEFT_CENTER, k, FontId::proportional(13.0), c_suave());
    let ancho_max = r.width() * 0.62;
    let mut texto = v.to_string();
    // Recorta valores largos para que no pisen la clave.
    let galeria = p.layout_no_wrap(texto.clone(), FontId::proportional(13.0), c_texto());
    if galeria.size().x > ancho_max {
        let n = (texto.chars().count() as f32 * ancho_max / galeria.size().x) as usize;
        texto = texto.chars().take(n.saturating_sub(1)).collect::<String>() + "…";
    }
    p.text(Pos2::new(r.right(), r.center().y), Align2::RIGHT_CENTER, texto, FontId::proportional(13.0), c_texto());
}

/// Separador horizontal discreto.
pub fn separador(ui: &mut egui::Ui) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 9.0), Sense::hover());
    ui.painter().line_segment([Pos2::new(r.left(), r.center().y), Pos2::new(r.right(), r.center().y)], Stroke::new(1.0, c_borde()));
}

/// Pestaña tipo píldora con contador opcional ("Edge  2/6").
pub fn pildora(ui: &mut egui::Ui, texto: &str, contador: Option<String>, sel: bool) -> egui::Response {
    let mut t = egui::text::LayoutJob::default();
    let fuente = FontId::proportional(13.0);
    t.append(texto, 0.0, egui::TextFormat::simple(fuente.clone(), if sel { c_texto() } else { c_suave() }));
    if let Some(c) = contador {
        t.append(&format!("  {c}"), 0.0, egui::TextFormat::simple(FontId::proportional(11.5), if sel { c_acento() } else { c_tenue() }));
    }
    let b = egui::Button::new(t)
        .fill(if sel { c_resaltado() } else { Color32::TRANSPARENT })
        .stroke(if sel { Stroke::new(1.0, c_acento().gamma_multiply(0.6)) } else { Stroke::new(1.0, c_borde().gamma_multiply(0.6)) })
        .corner_radius(20)
        .min_size(Vec2::new(0.0, 28.0));
    ui.add(b).on_hover_cursor(egui::CursorIcon::PointingHand)
}
