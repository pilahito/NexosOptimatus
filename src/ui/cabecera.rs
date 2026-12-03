use crate::app::*;
use crate::i18n::{t, tf};
use crate::sistema;
use crate::catalogo::{Ajuste, Categoria, AJUSTES};
use crate::tema::{icono, *};
use eframe::egui::{self, Align, Color32, Frame, Layout, RichText, Stroke, Vec2};

/// Id fijo del buscador global, para enfocarlo con Ctrl+K.
fn id_busqueda() -> egui::Id {
    egui::Id::unique("nexos-busqueda-global")
}

impl App {
    pub(crate) fn cabecera(&mut self, ui: &mut egui::Ui) {
        let (titulo, sub) = if !self.busqueda.trim().is_empty() {
            (t("Búsqueda").to_string(), format!("«{}»", self.busqueda.trim()))
        } else {
            match self.sec {
                Seccion::Panel => (t("Panel").to_string(), t("Estado del equipo en tiempo real").to_string()),
                Seccion::Presets => (t("Modos").to_string(), t("Cada modo incluye el anterior").to_string()),
                Seccion::Info => (t("Información").to_string(), t("Hardware y sistema, solo lectura").to_string()),
                Seccion::Cat(c) => {
                    let total = AJUSTES.iter().filter(|a| a.cat == c).count();
                    (t(c.nombre()).to_string(), tf("{} ajustes · todos reversibles", &[&total]))
                }
                Seccion::Limpieza => (t("Limpieza").to_string(), t("Archivos temporales con más de 24 horas").to_string()),
                Seccion::Compresion => (t("Compresión").to_string(), t("Juegos y programas ocupan menos sin dejar de funcionar").to_string()),
                Seccion::Arranque => (t("Arranque").to_string(), t("Programas que se abren al iniciar Windows").to_string()),
                Seccion::Apps => (t("Debloat").to_string(), t("Apps preinstaladas y navegadores").to_string()),
                Seccion::Instalar => (t("Instalar apps").to_string(), t("239 programas · winget oficial de Microsoft").to_string()),
                Seccion::Juegos => (t("Lanzador de juegos").to_string(), t("Steam, Epic Games y Prism Launcher").to_string()),
                Seccion::Herramientas => (t("Herramientas").to_string(), t("Reparaciones de Windows y herramientas internas").to_string()),
                Seccion::Configuracion => (t("Configuración").to_string(), t("Idioma, tema, arranque y actualizaciones").to_string()),
                Seccion::Acerca => (t("Acerca de").to_string(), crate::NOMBRE.to_string()),
            }
        };

        // Ctrl+K enfoca el buscador; Esc lo vacía.
        let ctx = ui.ctx().clone();
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::K)) {
            ctx.memory_mut(|m| m.request_focus(id_busqueda()));
        }

        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(negrita(titulo).size(24.0));
                ui.label(suave(sub).size(13.0));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                match self.admin {
                    Some(true) => pastilla(ui, &format!("{}  {}", icono::LOCK_KEY, t("Admin")), VERDE),
                    Some(false) => {
                        if boton(ui, icono::LOCK_KEY, t("Reabrir como admin")).on_hover_text("Sin permisos de administrador los ajustes del equipo fallan").clicked()
                            && sistema::reabrir_como_admin()
                        {
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    }
                    None => {
                        ui.spinner();
                    }
                }
                ui.add_space(6.0);

                // Aplicar cambios (N)
                let n = self.cola.len();
                let libre = self.lote.is_none();
                let texto = RichText::new(format!("{}  {} ({n})", icono::CHECK_CIRCLE, t("Aplicar cambios"))).color(if n > 0 { Color32::WHITE } else { c_tenue() });
                let b = egui::Button::new(texto)
                    .fill(if n > 0 { c_acento() } else { c_tarjeta() })
                    .stroke(if n > 0 { Stroke::NONE } else { Stroke::new(1.0, c_borde()) })
                    .corner_radius(9)
                    .min_size(Vec2::new(0.0, 32.0));
                if ui.add_enabled(n > 0 && libre, b).on_hover_text("Aplica todos los cambios pendientes de una vez").clicked() {
                    self.aplicar_cola();
                }
                if n > 0 && libre && ui.add(egui::Button::new(RichText::new(t("Descartar")).color(c_suave())).frame(false)).clicked() {
                    self.cola.descartar();
                }
                ui.add_space(8.0);

                // Buscador global
                Frame::new().fill(c_tarjeta()).stroke(Stroke::new(1.0, c_borde())).corner_radius(9).inner_margin(egui::Margin::symmetric(10, 5)).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if !self.busqueda.is_empty() && ui.add(egui::Button::new(RichText::new(icono::CERRAR).color(c_tenue())).frame(false)).clicked() {
                            self.busqueda.clear();
                        }
                        let r = ui.add(
                            egui::TextEdit::singleline(&mut self.busqueda)
                                .id(id_busqueda())
                                .hint_text(t("Buscar ajuste…  Ctrl+K"))
                                .frame(Frame::NONE)
                                .align(egui::Align2::LEFT_CENTER)
                                .desired_width(190.0),
                        );
                        if r.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                            self.busqueda.clear();
                        }
                        ui.label(RichText::new(icono::BUSCAR).color(c_tenue()));
                    });
                });
            });
        });
    }

    /// Resultados del buscador global: ajustes de todas las categorías, con su interruptor.
    pub(crate) fn resultados_busqueda(&mut self, ui: &mut egui::Ui) {
        let f = self.busqueda.trim().to_lowercase();
        let lista: Vec<&'static Ajuste> = AJUSTES
            .iter()
            .filter(|a| {
                a.titulo.to_lowercase().contains(&f)
                    || a.desc.to_lowercase().contains(&f)
                    || a.id.contains(&f)
                    || a.cat.nombre().to_lowercase().contains(&f)
            })
            .collect();
        ui.label(suave(tf("{} resultados", &[&lista.len()])).size(12.5));
        ui.add_space(8.0);
        if lista.is_empty() {
            ui.label(suave("Nada coincide. Prueba con otra palabra: «telemetría», «xbox», «red», «energía»…"));
            return;
        }
        ui.columns(2, |cols| {
            for (i, a) in lista.into_iter().enumerate() {
                let col = &mut cols[i % 2];
                col.label(RichText::new(t(a.cat.nombre()).to_uppercase()).size(10.0).color(c_tenue()));
                if a.cat == Categoria::Servicios {
                    self.tarjeta_servicio(col, a);
                } else {
                    let (ico, color) = estilo_categoria(a.cat);
                    self.tarjeta_ajuste(col, a, ico, color);
                }
                col.add_space(10.0);
            }
        });
    }
}
