//! Instalador de NexosOptimatus con la identidad de NexWin11-OS (colores de nexui).
//! Con `--desinstalar` (o si se llama desinstalar.exe) hace de desinstalador.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod instalar;

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Layout, Mesh, Pos2, Rect,
    RichText, Sense, Shape, Stroke, Vec2, ViewportCommand,
};
use instalar::{Opciones, NOMBRE, VERSION};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;

// Paleta de nexui (NexWin11-OS).
const FONDO: Color32 = Color32::from_rgb(0x0B, 0x11, 0x20);
const BARRA: Color32 = Color32::from_rgb(0x0D, 0x14, 0x25);
const TARJETA: Color32 = Color32::from_rgb(0x11, 0x18, 0x27);
const TARJETA2: Color32 = Color32::from_rgb(0x0F, 0x17, 0x2A);
const LINEA: Color32 = Color32::from_rgb(0x1E, 0x29, 0x3B);
const TEXTO: Color32 = Color32::from_rgb(0xE2, 0xE8, 0xF0);
const SUAVE: Color32 = Color32::from_rgb(0x94, 0xA3, 0xB8);
const TENUE: Color32 = Color32::from_rgb(0x64, 0x74, 0x8B);
const VIOLETA: Color32 = Color32::from_rgb(0x7C, 0x5C, 0xFF);
const CIAN: Color32 = Color32::from_rgb(0x22, 0xD3, 0xEE);
const VERDE: Color32 = Color32::from_rgb(0x22, 0xC5, 0x5E);
const ROJO: Color32 = Color32::from_rgb(0xEF, 0x44, 0x44);

fn main() -> eframe::Result {
    let desinstalar = std::env::args().any(|a| a == "--desinstalar")
        || std::env::current_exe().ok().and_then(|p| p.file_name().map(|n| n.to_string_lossy().eq_ignore_ascii_case(instalar::DESINSTALADOR))).unwrap_or(false);
    let titulo = if desinstalar { format!("Desinstalar {NOMBRE}") } else { format!("Instalar {NOMBRE}") };
    let opciones = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(&titulo)
            .with_inner_size([620.0, 460.0])
            .with_resizable(false)
            .with_decorations(false),
        ..Default::default()
    };
    eframe::run_native(&titulo, opciones, Box::new(move |cc| Ok(Box::new(Instalador::new(cc, desinstalar)))))
}

enum Msg {
    Avance(f32, String),
    Fin(Result<String, String>),
}

#[derive(PartialEq)]
enum Pagina {
    Opciones,
    Trabajando,
    Hecho,
}

struct Instalador {
    desinstalar: bool,
    pagina: Pagina,
    carpeta: String,
    escritorio: bool,
    menu_inicio: bool,
    abrir_al_terminar: bool,
    borrar_datos: bool,
    error: Option<String>,
    avance: f32,
    paso: String,
    resultado: Option<Result<String, String>>,
    instalada_en: Option<PathBuf>,
    rx: Option<Receiver<Msg>>,
}

impl Instalador {
    fn new(cc: &eframe::CreationContext<'_>, desinstalar: bool) -> Self {
        fuentes(&cc.egui_ctx);
        visuales(&cc.egui_ctx);
        Instalador {
            desinstalar,
            pagina: Pagina::Opciones,
            carpeta: instalar::carpeta_por_defecto().display().to_string(),
            escritorio: true,
            menu_inicio: true,
            abrir_al_terminar: true,
            borrar_datos: false,
            error: None,
            avance: 0.0,
            paso: String::new(),
            resultado: None,
            instalada_en: None,
            rx: None,
        }
    }

    fn empezar(&mut self, ctx: &egui::Context) {
        let (tx, rx) = channel();
        let ctx2 = ctx.clone();
        let tx2 = tx.clone();
        let avisar = move |f: f32, t: &str| {
            let _ = tx2.send(Msg::Avance(f, t.to_string()));
            ctx2.request_repaint();
        };
        let ctx3 = ctx.clone();
        if self.desinstalar {
            let Some(dir) = instalar::carpeta_actual() else {
                self.error = Some("No sé desde qué carpeta me ejecuto.".into());
                return;
            };
            let borrar = self.borrar_datos;
            self.instalada_en = Some(dir.clone());
            std::thread::spawn(move || {
                let r = instalar::desinstalar(&dir, borrar, &avisar);
                let _ = tx.send(Msg::Fin(r));
                ctx3.request_repaint();
            });
        } else {
            let carpeta = match instalar::validar_carpeta(&self.carpeta) {
                Ok(c) => c,
                Err(e) => {
                    self.error = Some(e);
                    return;
                }
            };
            self.instalada_en = Some(carpeta.clone());
            let o = Opciones { carpeta, escritorio: self.escritorio, menu_inicio: self.menu_inicio };
            std::thread::spawn(move || {
                let r = instalar::instalar(&o, &avisar);
                let _ = tx.send(Msg::Fin(r));
                ctx3.request_repaint();
            });
        }
        self.error = None;
        self.pagina = Pagina::Trabajando;
        self.rx = Some(rx);
    }

    fn recibir(&mut self) {
        let Some(rx) = &self.rx else { return };
        while let Ok(m) = rx.try_recv() {
            match m {
                Msg::Avance(f, t) => {
                    self.avance = f;
                    self.paso = t;
                }
                Msg::Fin(r) => {
                    self.resultado = Some(r);
                    self.pagina = Pagina::Hecho;
                }
            }
        }
    }

    fn examinar(&mut self) {
        // Diálogo de carpetas de Windows (Windows Forms) sin añadir dependencias.
        let script = "Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.FolderBrowserDialog; \
                      $d.Description = 'Carpeta donde instalar NexosOptimatus'; if ($d.ShowDialog() -eq 'OK') { $d.SelectedPath }";
        let mut cmd = std::process::Command::new("powershell");
        cmd.args(["-NoProfile", "-STA", "-ExecutionPolicy", "Bypass", "-Command", script]);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        if let Ok(o) = cmd.output() {
            let elegida = String::from_utf8_lossy(&o.stdout).trim().to_string();
            if !elegida.is_empty() {
                let p = PathBuf::from(&elegida);
                // Si eligen una carpeta genérica, se instala en una subcarpeta propia.
                let final_ = if p.file_name().map(|n| n.to_string_lossy().eq_ignore_ascii_case(NOMBRE)).unwrap_or(false) { p } else { p.join(NOMBRE) };
                self.carpeta = final_.display().to_string();
            }
        }
    }
}

impl eframe::App for Instalador {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.recibir();
        let ctx = ui.ctx().clone();

        egui::Panel::top("barra")
            .exact_size(40.0)
            .resizable(false)
            .frame(egui::Frame::new().fill(BARRA).inner_margin(egui::Margin { left: 12, right: 6, top: 4, bottom: 4 }).stroke(Stroke::new(1.0, LINEA)))
            .show(ui, |ui| {
                let r = ui.max_rect();
                if ui.interact(r, ui.make_persistent_id("arrastre"), Sense::click_and_drag()).drag_started() {
                    ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                }
                ui.horizontal_centered(|ui| {
                    logo(ui, 22.0);
                    ui.add_space(4.0);
                    ui.label(RichText::new(NOMBRE).size(14.0).strong().color(TEXTO));
                    ui.label(RichText::new(if self.desinstalar { "Desinstalador" } else { "Instalador" }).size(11.5).color(TENUE));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let trabajando = self.pagina == Pagina::Trabajando;
                        if boton_cerrar(ui, !trabajando) {
                            ctx.send_viewport_cmd(ViewportCommand::Close);
                        }
                    });
                });
            });

        egui::CentralPanel::default().frame(egui::Frame::new().fill(FONDO).inner_margin(28)).show(ui, |ui| match self.pagina {
            Pagina::Opciones => self.pagina_opciones(ui),
            Pagina::Trabajando => self.pagina_trabajando(ui),
            Pagina::Hecho => self.pagina_hecho(ui),
        });
    }
}

impl Instalador {
    fn pagina_opciones(&mut self, ui: &mut egui::Ui) {
        if self.desinstalar {
            ui.label(RichText::new(format!("Desinstalar {NOMBRE}")).size(26.0).strong().color(TEXTO));
            ui.label(RichText::new("Se quitan el programa, sus accesos directos y su entrada en «Agregar o quitar programas».").size(13.0).color(SUAVE));
            ui.add_space(18.0);
            tarjeta(ui, |ui| {
                ui.checkbox(&mut self.borrar_datos, "Borrar también mis ajustes y el registro de cambios");
                ui.label(
                    RichText::new("Recomendado dejarlo sin marcar: el registro de cambios (cambios.log) sirve para deshacer ajustes si vuelves a instalar.")
                        .size(12.0)
                        .color(TENUE),
                );
                ui.add_space(4.0);
                ui.label(RichText::new("Los ajustes que ya aplicaste a Windows no se deshacen al desinstalar: usa «Deshacer» en la app antes si quieres volver atrás.").size(12.0).color(TENUE));
            });
        } else {
            ui.label(RichText::new(format!("Instalar {NOMBRE} {VERSION}")).size(26.0).strong().color(TEXTO));
            ui.label(RichText::new("Optimizador de Windows 11, de código abierto. No necesita permisos de administrador para instalarse.").size(13.0).color(SUAVE));
            ui.add_space(18.0);
            tarjeta(ui, |ui| {
                ui.label(RichText::new("Carpeta de instalación").size(12.5).color(SUAVE));
                ui.horizontal(|ui| {
                    let ancho = ui.available_width() - 110.0;
                    ui.add(egui::TextEdit::singleline(&mut self.carpeta).desired_width(ancho).font(FontId::proportional(14.0)));
                    if ui.button("Examinar…").clicked() {
                        self.examinar();
                    }
                });
                ui.add_space(8.0);
                ui.checkbox(&mut self.escritorio, "Acceso directo en el escritorio");
                ui.checkbox(&mut self.menu_inicio, "Acceso directo en el menú Inicio");
                ui.checkbox(&mut self.abrir_al_terminar, "Abrir NexosOptimatus al terminar");
            });
        }
        if let Some(e) = &self.error {
            ui.add_space(10.0);
            ui.label(RichText::new(e).size(13.0).color(ROJO));
        }
        ui.with_layout(Layout::bottom_up(Align::Max), |ui| {
            let texto = if self.desinstalar { "Desinstalar" } else { "Instalar" };
            let color = if self.desinstalar { ROJO } else { VIOLETA };
            let b = egui::Button::new(RichText::new(texto).size(15.0).strong().color(Color32::WHITE)).fill(color).min_size(Vec2::new(150.0, 38.0)).corner_radius(9);
            if ui.add(b).clicked() {
                let ctx = ui.ctx().clone();
                self.empezar(&ctx);
            }
        });
    }

    fn pagina_trabajando(&mut self, ui: &mut egui::Ui) {
        ui.add_space(60.0);
        ui.vertical_centered(|ui| {
            ui.label(RichText::new(if self.desinstalar { "Desinstalando…" } else { "Instalando…" }).size(24.0).strong().color(TEXTO));
            ui.add_space(14.0);
        });
        barra_degradado(ui, self.avance, 10.0);
        ui.add_space(8.0);
        ui.label(RichText::new(&self.paso).size(12.5).color(SUAVE));
    }

    fn pagina_hecho(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let ok = matches!(self.resultado, Some(Ok(_)));
        ui.add_space(50.0);
        ui.vertical_centered(|ui| {
            let (r, _) = ui.allocate_exact_size(Vec2::splat(56.0), Sense::hover());
            let c = if ok { VERDE } else { ROJO };
            ui.painter().circle_filled(r.center(), 26.0, c.gamma_multiply(0.18));
            ui.painter().circle_stroke(r.center(), 26.0, Stroke::new(2.0, c));
            let p = r.center();
            if ok {
                ui.painter().add(Shape::line(vec![p + Vec2::new(-11.0, 1.0), p + Vec2::new(-3.0, 9.0), p + Vec2::new(12.0, -8.0)], Stroke::new(3.0, c)));
            } else {
                ui.painter().line_segment([p + Vec2::new(-9.0, -9.0), p + Vec2::new(9.0, 9.0)], Stroke::new(3.0, c));
                ui.painter().line_segment([p + Vec2::new(-9.0, 9.0), p + Vec2::new(9.0, -9.0)], Stroke::new(3.0, c));
            }
            ui.add_space(12.0);
            let (titulo, detalle) = match &self.resultado {
                Some(Ok(t)) => (if self.desinstalar { "Desinstalado" } else { "Instalado" }, t.clone()),
                Some(Err(e)) => ("No se pudo terminar", e.clone()),
                None => ("", String::new()),
            };
            ui.label(RichText::new(titulo).size(24.0).strong().color(TEXTO));
            ui.add_space(4.0);
            ui.label(RichText::new(detalle).size(13.0).color(SUAVE));
        });
        ui.with_layout(Layout::bottom_up(Align::Max), |ui| {
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let texto = if ok && !self.desinstalar && self.abrir_al_terminar { "Abrir y cerrar" } else { "Cerrar" };
                    let b = egui::Button::new(RichText::new(texto).size(15.0).strong().color(Color32::WHITE)).fill(VIOLETA).min_size(Vec2::new(150.0, 38.0)).corner_radius(9);
                    if ui.add(b).clicked() {
                        if let Some(dir) = &self.instalada_en {
                            if ok && !self.desinstalar && self.abrir_al_terminar {
                                instalar::abrir(dir);
                            }
                            if ok && self.desinstalar {
                                instalar::borrarse_al_salir(dir);
                            }
                        }
                        ctx.send_viewport_cmd(ViewportCommand::Close);
                    }
                    if !ok && ui.button("Volver").clicked() {
                        self.pagina = Pagina::Opciones;
                        self.resultado = None;
                    }
                });
            });
        });
    }
}

// ---------- Estilo ----------

fn fuentes(ctx: &egui::Context) {
    let mut f = FontDefinitions::default();
    f.font_data.insert("inter".into(), Arc::new(FontData::from_static(include_bytes!("../../assets/fuentes/Inter-Regular.ttf"))));
    if let Some(v) = f.families.get_mut(&FontFamily::Proportional) {
        v.insert(0, "inter".into());
    }
    ctx.set_fonts(f);
}

fn visuales(ctx: &egui::Context) {
    ctx.set_visuals(egui::Visuals::dark());
    ctx.global_style_mut(|s| {
        let v = &mut s.visuals;
        v.panel_fill = FONDO;
        v.window_fill = TARJETA;
        v.extreme_bg_color = Color32::from_rgb(0x0A, 0x0F, 0x1C);
        v.override_text_color = Some(TEXTO);
        v.selection.bg_fill = VIOLETA;
        for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
            w.corner_radius = CornerRadius::same(8);
        }
        v.widgets.inactive.bg_fill = TARJETA2;
        v.widgets.inactive.weak_bg_fill = TARJETA2;
        v.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0x33, 0x41, 0x55));
        v.widgets.hovered.bg_fill = Color32::from_rgb(0x18, 0x15, 0x3A);
        v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x18, 0x15, 0x3A);
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, CIAN);
        v.widgets.active.bg_fill = VIOLETA;
        v.widgets.active.weak_bg_fill = VIOLETA;
        s.spacing.item_spacing = Vec2::new(10.0, 8.0);
        s.spacing.button_padding = Vec2::new(14.0, 6.0);
        s.spacing.interact_size.y = 30.0;
    });
}

fn tarjeta(ui: &mut egui::Ui, dentro: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new().fill(TARJETA).stroke(Stroke::new(1.0, LINEA)).corner_radius(12).inner_margin(16).show(ui, |ui| {
        ui.set_width(ui.available_width());
        dentro(ui);
    });
}

fn mezcla(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

fn logo(ui: &mut egui::Ui, tam: f32) {
    let (r, _) = ui.allocate_exact_size(Vec2::splat(tam), Sense::hover());
    let p = ui.painter();
    let mut m = Mesh::default();
    m.colored_vertex(r.left_top(), VIOLETA);
    m.colored_vertex(r.right_top(), mezcla(VIOLETA, CIAN, 0.5));
    m.colored_vertex(r.right_bottom(), CIAN);
    m.colored_vertex(r.left_bottom(), mezcla(VIOLETA, CIAN, 0.5));
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    p.add(Shape::mesh(m));
    p.rect_stroke(r.expand(1.5), (tam * 0.3) as u8, Stroke::new(3.0, BARRA), egui::StrokeKind::Inside);
    p.text(r.center(), Align2::CENTER_CENTER, "N", FontId::proportional(tam * 0.6), Color32::WHITE);
}

fn barra_degradado(ui: &mut egui::Ui, frac: f32, alto: f32) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), alto), Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same((alto / 2.0) as u8), LINEA);
    let f = frac.clamp(0.0, 1.0);
    if f <= 0.0 {
        return;
    }
    let ancho = (r.width() * f).max(alto);
    let lleno = Rect::from_min_size(r.min, Vec2::new(ancho, alto));
    let rr = alto / 2.0;
    let fin = mezcla(VIOLETA, CIAN, f);
    p.circle_filled(Pos2::new(lleno.left() + rr, lleno.center().y), rr, VIOLETA);
    p.circle_filled(Pos2::new(lleno.right() - rr, lleno.center().y), rr, fin);
    let c = lleno.shrink2(Vec2::new(rr, 0.0));
    let mut m = Mesh::default();
    m.colored_vertex(c.left_top(), VIOLETA);
    m.colored_vertex(c.right_top(), fin);
    m.colored_vertex(c.right_bottom(), fin);
    m.colored_vertex(c.left_bottom(), VIOLETA);
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    p.add(Shape::mesh(m));
}

fn boton_cerrar(ui: &mut egui::Ui, activo: bool) -> bool {
    let (r, resp) = ui.allocate_exact_size(Vec2::new(40.0, 28.0), if activo { Sense::click() } else { Sense::hover() });
    let encima = activo && resp.hovered();
    if encima {
        ui.painter().rect_filled(r, 7, ROJO);
    }
    let c = r.center();
    let s = Stroke::new(1.5, if encima { Color32::WHITE } else if activo { SUAVE } else { LINEA });
    ui.painter().line_segment([c + Vec2::new(-5.0, -5.0), c + Vec2::new(5.0, 5.0)], s);
    ui.painter().line_segment([c + Vec2::new(-5.0, 5.0), c + Vec2::new(5.0, -5.0)], s);
    resp.clicked() && activo
}
