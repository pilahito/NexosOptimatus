use crate::app::*;
use crate::i18n::{t, tf};
use crate::restauracion;
use crate::tema::{icono, *};
use eframe::egui::{self, Align, Frame, Layout, RichText, Vec2};

impl App {
    /// Alto del dock inferior según esté plegado o no.
    pub(crate) fn alto_dock(&self, ventana: f32) -> f32 {
        if self.dock_abierto {
            self.dock_alto.clamp(150.0, (ventana * 0.62).clamp(150.0, 620.0))
        } else {
            44.0
        }
    }

    /// Dock inferior fijo: progreso del trabajo en curso y consola de actividad plegable.
    pub(crate) fn registro(&mut self, ui: &mut egui::Ui) {
        if self.dock_abierto {
            let (r, grip) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 8.0), egui::Sense::drag());
            if grip.dragged() {
                self.dock_alto = (self.dock_alto - ui.input(|i| i.pointer.delta().y)).clamp(150.0, 620.0);
            }
            ui.painter().line_segment(
                [r.center() - Vec2::new(21.0, 0.0), r.center() + Vec2::new(21.0, 0.0)],
                egui::Stroke::new(2.0, if grip.hovered() || grip.dragged() { c_acento() } else { c_borde() }),
            );
            grip.on_hover_cursor(egui::CursorIcon::ResizeVertical)
                .on_hover_text(t("Arrastra para cambiar la altura"));
        }
        ui.horizontal(|ui| {
            let flecha = if self.dock_abierto { "▾" } else { "▸" };
            if ui
                .add(egui::Button::new(RichText::new(format!("{flecha}  {}  {}", icono::TERMINAL, t("Actividad"))).color(c_suave())).frame(false))
                .on_hover_text(if self.dock_abierto { "Plegar la consola" } else { "Desplegar la consola" })
                .clicked()
            {
                self.dock_abierto = !self.dock_abierto;
            }
            if self.dock_abierto {
                let grande = self.dock_alto >= 320.0;
                let ajuste = if grande { "Reducir registro" } else { "Ampliar registro" };
                if ui.small_button(if grande { "↘" } else { "↖" }).on_hover_text(t(ajuste)).clicked() {
                    self.dock_alto = if grande { 220.0 } else { 430.0 };
                }
            }
            ui.add_space(10.0);
            ui.checkbox(&mut self.crear_punto, t("Punto de restauración antes del primer cambio"));
            if restauracion::ya_creado() {
                pastilla(ui, &format!("{}  {}", icono::CHECK_CIRCLE, t("Punto creado")), VERDE);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if let Some((hechos, total)) = self.lote {
                    ui.label(RichText::new(tf("Aplicando {}/{}", &[&hechos, &total])).color(c_acento()));
                    let frac = if total > 0 { hechos as f32 / total as f32 } else { 0.0 };
                    ui.allocate_ui(Vec2::new(200.0, 10.0), |ui| barra(ui, frac, c_acento(), 6.0));
                } else if self.ocupado > 0 {
                    ui.label(RichText::new(tf("Trabajando ({})", &[&self.ocupado])).color(c_acento()));
                    ui.spinner();
                } else {
                    ui.label(RichText::new(format!("{}  {}", icono::CHECK_CIRCLE, t("Listo"))).color(c_tenue()));
                }
                if !self.cola.is_empty() {
                    ui.add_space(10.0);
                    pastilla(ui, &tf("{} pendientes", &[&self.cola.len()]), AMBAR);
                }
                if self.dock_abierto && !self.log.is_empty() {
                    ui.add_space(10.0);
                    if ui.add(egui::Button::new(RichText::new(t("Copiar")).color(c_tenue())).frame(false)).clicked() {
                        ui.ctx().copy_text(self.log.join("\n"));
                    }
                }
            });
        });
        if !self.dock_abierto {
            return;
        }
        ui.add_space(4.0);
        Frame::new().fill(c_consola()).corner_radius(8).inner_margin(8).show(ui, |ui| {
            egui::ScrollArea::vertical().stick_to_bottom(true).auto_shrink([false, false]).show(ui, |ui| {
                if self.log.is_empty() {
                    ui.label(RichText::new(t("Sin actividad todavía.")).monospace().size(12.0).color(c_tenue()));
                }
                for l in &self.log {
                    let error = l.contains("ERROR");
                    let (hora, resto) = l.split_once("  ").unwrap_or(("", l));
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(hora).monospace().size(12.0).color(c_acento().gamma_multiply(0.8)));
                        ui.label(RichText::new(resto).monospace().size(12.0).color(if error { ROJO } else { c_suave() }));
                    });
                }
            });
        });
    }
}
