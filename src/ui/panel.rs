use crate::app::*;
use crate::i18n::{t, tf};
use crate::catalogo::{Preset, AJUSTES};
use crate::tema::{icono, *};
use crate::{diagnostico, monitor};
use eframe::egui::{self, Align, Align2, Color32, CornerRadius, FontId, Layout, Pos2, RichText, Sense, Stroke, Vec2};

impl App {
    pub(crate) fn panel(&mut self, ui: &mut egui::Ui) {
        let m = self.historial.back().copied();
        let activos = self.estados.values().filter(|e| **e == Estado::Activo).count();
        let diag = self.diag.clone();
        ui.columns(4, |cols| {
            let cpu_nombre = diag.as_ref().map(|d| d.cpu.replace("(R)", "").replace("(TM)", "")).unwrap_or_default();
            let gpu_nombre = diag.as_ref().map(|d| gpu_principal(&d.gpu)).unwrap_or_default();
            tarjeta_metrica(&mut cols[0], icono::CPU, "CPU", c_acento(), m.map(|m| m.cpu), &cpu_nombre, None);
            tarjeta_metrica(&mut cols[1], icono::MEMORY, "RAM", VIOLETA, m.map(|m| m.ram_pct()),
                &m.map(|m| format!("{:.1} de {:.1} GB", m.ram_total_gb - m.ram_libre_gb, m.ram_total_gb)).unwrap_or_default(), None);
            let vram = m.and_then(|m| m.gpu_vram_mib).map(texto_vram).unwrap_or_else(|| t("VRAM dedicada: N/D").to_string());
            let gpu_sub = if gpu_nombre.is_empty() { vram } else { format!("{gpu_nombre}\n{vram}") };
            tarjeta_metrica(&mut cols[2], icono::GRAPHICS_CARD, "GPU", VERDE, m.and_then(|m| m.gpu_uso), &gpu_sub,
                m.and_then(|m| m.gpu_temp).map(|t| format!("{t:.0} °C")));
            tarjeta_metrica(&mut cols[3], icono::HARD_DRIVE, t("Disco C:"), CIAN, m.map(|m| m.disco_pct()),
                &m.map(|m| format!("{:.1} GB libres", m.disco_libre_gb)).unwrap_or_default(), None);
        });

        ui.add_space(12.0);
        self.accesos_rapidos(ui);
        ui.add_space(12.0);
        tarjeta().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                insignia(ui, icono::TREND_UP, c_acento(), 30.0);
                ui.vertical(|ui| {
                    ui.label(negrita(t("Uso del sistema")).size(15.0));
                    ui.label(suave(t("Últimos 3 minutos · se actualiza cada 2 s")).size(12.0));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    leyenda(ui, "GPU", VERDE);
                    leyenda(ui, "RAM", VIOLETA);
                    leyenda(ui, "CPU", c_acento());
                });
            });
            ui.add_space(8.0);
            self.grafica(ui);
        });

        ui.add_space(12.0);
        ui.columns(3, |cols| {
            tarjeta().show(&mut cols[0], |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    insignia(ui, icono::WINDOWS, c_acento(), 30.0);
                    ui.label(negrita(t("Sistema")).size(15.0));
                });
                ui.add_space(6.0);
                match &diag {
                    Some(d) => {
                        fila(ui, "Windows", &d.so);
                        fila(ui, t("Plan de energía"), d.plan_energia.split('(').nth(1).unwrap_or("—").trim_end_matches(')'));
                        fila(ui, t("Modo juego"), &d.modo_juego);
                        fila(ui, t("Juegos detectados"), &d.juegos.len().to_string());
                    }
                    None => {
                        ui.spinner();
                    }
                }
            });
            tarjeta().show(&mut cols[1], |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    insignia(ui, icono::SHIELD_CHECK, VERDE, 30.0);
                    ui.label(negrita(t("Optimización")).size(15.0));
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(negrita(activos.to_string()).size(30.0).color(VERDE));
                    ui.label(suave(tf("de {} ajustes activos", &[&AJUSTES.len()])));
                });
                barra(ui, activos as f32 / AJUSTES.len() as f32, VERDE, 6.0);
                ui.add_space(8.0);
                let sugs = diagnostico::sugerencias(&self.datos_sugerencias()).len();
                if sugs == 0 {
                    ui.label(RichText::new(format!("{}  {}", icono::CHECK_CIRCLE, t("Sin avisos pendientes"))).size(12.5).color(VERDE));
                } else if boton(ui, icono::WARNING, &tf("{} sugerencias", &[&sugs])).clicked() {
                    self.sec = Seccion::Info;
                    self.pestana_info = 0;
                }
            });
            tarjeta().show(&mut cols[2], |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    insignia(ui, icono::STACK, VIOLETA, 30.0);
                    ui.label(negrita(t("Lo que más RAM usa")).size(15.0));
                });
                ui.add_space(6.0);
                match &diag {
                    Some(d) => {
                        let max = d.procesos.iter().map(|p| p.mb).max().unwrap_or(1).max(1) as f32;
                        for p in d.procesos.iter().take(5) {
                            fila(ui, &p.nombre, &mb_a_texto(p.mb));
                            barra(ui, p.mb as f32 / max, VIOLETA.gamma_multiply(0.8), 3.0);
                            ui.add_space(2.0);
                        }
                    }
                    None => {
                        ui.spinner();
                    }
                }
            });
        });
    }

    /// Fila de accesos rápidos del Panel: lo que más se usa, a un clic.
    pub(crate) fn accesos_rapidos(&mut self, ui: &mut egui::Ui) {
        let mut accion = None;
        ui.columns(6, |cols| {
            let botones: [(&str, &str, Color32, u8); 6] = [
                (icono::MEMORY, t("Liberar RAM"), VIOLETA, 0),
                (icono::APP_WINDOW, if self.mini_monitor { t("Ocultar monitor") } else { t("Monitor flotante") }, CIAN, 1),
                (icono::BROOM, t("Limpieza"), VERDE, 2),
                (icono::GAME_CONTROLLER, t("Lanzador"), ROSA, 3),
                (icono::SHIELD_CHECK, t("Blindar privacidad"), c_acento(), 4),
                (icono::FILE_HTML, t("Informe HTML"), AMBAR, 5),
            ];
            for (col, (ico, texto, color, id)) in cols.iter_mut().zip(botones) {
                let r = tarjeta().show(col, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.vertical_centered(|ui| {
                        insignia(ui, ico, color, 30.0);
                        ui.add_space(2.0);
                        ui.label(RichText::new(texto).size(12.5).color(c_texto()));
                    });
                });
                let resp = col.interact(r.response.rect, egui::Id::unique(("acceso", id)), Sense::click());
                if resp.hovered() {
                    col.painter().rect_stroke(r.response.rect, CornerRadius::same(12), Stroke::new(1.0, color.gamma_multiply(0.6)), egui::StrokeKind::Inside);
                }
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    accion = Some(id);
                }
            }
        });
        match accion {
            Some(0) => self.ejecutar_sugerencia(diagnostico::AccionSugerida::LiberarRam),
            Some(1) => self.mini_monitor = !self.mini_monitor,
            Some(2) => self.sec = Seccion::Limpieza,
            Some(3) => self.sec = Seccion::Juegos,
            Some(4) => self.confirmar = Some(Confirmar::Preset(Preset::Seguro)),
            Some(5) => self.exportar_informe(),
            _ => {}
        }
    }

    pub(crate) fn grafica(&self, ui: &mut egui::Ui) {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 190.0), Sense::hover());
        let p = ui.painter();
        let izq = rect.left() + 40.0;
        for v in [0.0, 25.0, 50.0, 75.0, 100.0] {
            let y = rect.bottom() - rect.height() * v / 100.0;
            p.line_segment([Pos2::new(izq, y), Pos2::new(rect.right(), y)], Stroke::new(1.0, c_borde().gamma_multiply(0.7)));
            p.text(Pos2::new(rect.left(), y), Align2::LEFT_CENTER, format!("{v:.0}%"), FontId::proportional(11.0), c_tenue());
        }
        if self.historial.len() < 2 {
            p.text(rect.center(), Align2::CENTER_CENTER, t("Recogiendo datos…"), FontId::proportional(13.0), c_suave());
            return;
        }
        let ancho = rect.right() - izq;
        let n = 90.0;
        let desplaz = n - self.historial.len() as f32;
        let punto = |i: usize, v: f32| {
            let x = izq + ancho * (i as f32 + desplaz) / (n - 1.0);
            Pos2::new(x, rect.bottom() - rect.height() * v.clamp(0.0, 100.0) / 100.0)
        };
        let serie_de = |f: &dyn Fn(&monitor::Muestra) -> Option<f32>| -> Vec<Pos2> {
            self.historial.iter().enumerate().filter_map(|(i, m)| f(m).map(|v| punto(i, v))).collect()
        };
        serie(p, &serie_de(&|m| m.gpu_uso), rect.bottom(), VERDE);
        serie(p, &serie_de(&|m| Some(m.ram_pct())), rect.bottom(), VIOLETA);
        serie(p, &serie_de(&|m| Some(m.cpu)), rect.bottom(), c_acento());
    }

    pub(crate) fn ventana_mini(&mut self, ctx: &egui::Context) {
        let m = self.historial.back().copied();
        let preferencias = self.config.monitor;
        let fps = if preferencias.mostrar_fps { self.texto_fps() } else { None };
        let mut cerrar = false;
        let (constructor, fuente) = constructor_mini(preferencias, fps.is_some());
        ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("titan-mini"), constructor, |ui, _clase| {
            if ui.ctx().input(|i| i.viewport().close_requested()) {
                cerrar = true;
            }
            let (r, resp) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
            if resp.drag_started() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
            if resp.double_clicked() {
                cerrar = true;
            }
            let p = ui.painter();
            let bg = c_tarjeta();
            let fondo = Color32::from_rgba_unmultiplied(bg.r(), bg.g(), bg.b(), preferencias.alpha());
            p.rect_filled(r, CornerRadius::same(15), fondo);
            p.rect_stroke(r.shrink(0.5), CornerRadius::same(15), Stroke::new(1.0, c_borde()), egui::StrokeKind::Inside);
            let texto = match m {
                Some(m) => {
                    let gpu = m.gpu_temp.map(|t| format!("   GPU {t:.0} °C")).unwrap_or_default();
                    let fps = fps.as_ref().map(|f| format!("{f}   ")).unwrap_or_default();
                    format!("{}   {fps}RAM {:.0}%   CPU {:.0}%{gpu}", icono::LIGHTNING, m.ram_pct(), m.cpu)
                }
                None => fps.as_ref().map(|f| format!("{}   {f}", icono::LIGHTNING))
                    .unwrap_or_else(|| format!("{}   {}", icono::LIGHTNING, t("Midiendo…"))),
            };
            let fuente = FontId::proportional(fuente);
            let texto = m.and_then(|m| m.gpu_vram_mib).map(texto_vram).and_then(|vram| {
                let linea = format!("{texto}   {vram}");
                (p.layout_no_wrap(linea.clone(), fuente.clone(), c_texto()).size().x <= r.width() - 12.0)
                    .then_some(linea)
            }).unwrap_or(texto);
            p.text(r.center(), Align2::CENTER_CENTER, texto, fuente, c_texto());
            resp.on_hover_text(t("Arrastra para mover · doble clic para cerrar"));
        });
        if cerrar {
            self.mini_monitor = false;
        }
    }
}

fn texto_vram((usada, total): (u32, u32)) -> String {
    format!("VRAM {:.1}/{:.1} GiB", f64::from(usada) / 1024.0, f64::from(total) / 1024.0)
}

fn constructor_mini(cfg: crate::config::PreferenciasMonitor, fps: bool) -> (egui::ViewportBuilder, f32) {
    let (medidas, fuente) = cfg.medidas(fps);
    let nivel = if cfg.encima { egui::WindowLevel::AlwaysOnTop } else { egui::WindowLevel::Normal };
    (egui::ViewportBuilder::default()
        .with_title("Nexos mini")
        .with_inner_size(medidas)
        .with_decorations(false)
        .with_transparent(true)
        .with_resizable(false)
        .with_taskbar(false)
        .with_window_level(nivel), fuente)
}

pub(crate) fn tarjeta_metrica(ui: &mut egui::Ui, ico: &str, titulo: &str, color: Color32, pct: Option<f32>, sub: &str, extra: Option<String>) {
    tarjeta().show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            insignia(ui, ico, color, 30.0);
            ui.label(negrita(titulo).size(14.0));
            if let Some(e) = &extra {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| pastilla(ui, e, color_pct(e.trim_end_matches(" °C").parse::<f32>().unwrap_or(0.0) + 15.0)));
            }
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            match pct {
                Some(p) => anillo(ui, p, if titulo == "CPU" || titulo == "GPU" { color } else { color_pct(p).max_with(color) }, 34.0, &format!("{p:.0}%")),
                None => anillo(ui, 0.0, color, 34.0, "—"),
            }
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.add_space(14.0);
                ui.label(suave(sub).size(12.0));
            });
        });
    });
}

pub(crate) trait ColorMax {
    fn max_with(self, otro: Color32) -> Color32;
}

impl ColorMax for Color32 {
    /// Usa el color de aviso solo si el uso es alto; si no, el color propio de la tarjeta.
    fn max_with(self, otro: Color32) -> Color32 {
        if self == VERDE { otro } else { self }
    }
}

pub(crate) fn leyenda(ui: &mut egui::Ui, t: &str, c: Color32) {
    ui.label(RichText::new(t).size(12.0).color(c_suave()));
    let (r, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
    ui.painter().circle_filled(r.center(), 4.0, c);
    ui.add_space(8.0);
}

/// Windows también lista adaptadores virtuales (monitores virtuales, escritorio remoto).
/// Se elige la gráfica real: NVIDIA, AMD o Intel; si no hay, la primera.
pub fn gpu_principal(lista: &str) -> String {
    let todas: Vec<&str> = lista.split(", ").map(str::trim).filter(|s| !s.is_empty()).collect();
    let reales = ["nvidia", "geforce", "radeon", "amd", "intel"];
    todas
        .iter()
        .find(|g| reales.iter().any(|r| g.to_lowercase().contains(r)))
        .or(todas.first())
        .map(|s| s.to_string())
        .unwrap_or_default()
}

pub(crate) fn mb_a_texto(mb: u64) -> String {
    if mb >= 1024 { format!("{:.1} GB", mb as f32 / 1024.0) } else { format!("{mb} MB") }
}

#[cfg(test)]
mod tests {
    #[test]
    fn preferencias_monitor_cambian_ventana_al_vuelo() {
        use eframe::egui::{ViewportCommand, WindowLevel};
        let base = crate::config::PreferenciasMonitor::default();
        let (mut ventana, fuente) = super::constructor_mini(base, false);
        let (ampliada, fuente_ampliada) = super::constructor_mini(
            crate::config::PreferenciasMonitor { tamano: 2, encima: false, ..base }, true
        );
        let (comandos, recrear) = ventana.patch(ampliada);
        assert!(!recrear);
        assert!(fuente_ampliada > fuente);
        assert!(comandos.iter().any(|cmd| matches!(cmd, ViewportCommand::WindowLevel(WindowLevel::Normal))));
        assert!(comandos.iter().any(|cmd| matches!(cmd, ViewportCommand::InnerSize(s) if s.x > 400.0)));
    }

    #[test]
    fn elige_la_gpu_real() {
        assert_eq!(super::gpu_principal("Virtual Desktop Monitor, NVIDIA GeForce RTX 3060"), "NVIDIA GeForce RTX 3060");
        assert_eq!(super::gpu_principal("Microsoft Basic Display Adapter"), "Microsoft Basic Display Adapter");
        assert_eq!(super::gpu_principal(""), "");
    }
}
