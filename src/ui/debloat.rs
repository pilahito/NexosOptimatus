use crate::app::*;
use crate::catalogo::{self, Ajuste, AJUSTES};
use crate::debloat;
use crate::tema::{icono, *};
use eframe::egui::{self, Align, Color32, Layout, RichText, Vec2};

impl App {
    pub(crate) fn seccion_apps(&mut self, ui: &mut egui::Ui) {
        // Pestañas: Windows + un navegador por pestaña, con contador.
        let instaladas = self.apps.as_ref().map(|inst| debloat::APPS.iter().filter(|a| debloat::esta_instalada(a, inst)).count());
        ui.horizontal(|ui| {
            let c = instaladas.map(|n| format!("{n} instaladas"));
            if pildora(ui, &format!("{}  Windows", icono::WINDOWS), c, self.pestana_debloat == 0).clicked() {
                self.pestana_debloat = 0;
            }
            for (i, (nav, _)) in catalogo::NAVEGADORES.iter().enumerate() {
                let lista: Vec<&Ajuste> = AJUSTES.iter().filter(|a| catalogo::navegador(a) == Some(nav)).collect();
                let activos = lista.iter().filter(|a| self.estados.get(a.id) == Some(&Estado::Activo)).count();
                if pildora(ui, &format!("{}  {nav}", icono::GLOBE), Some(format!("{activos}/{}", lista.len())), self.pestana_debloat == i + 1).clicked() {
                    self.pestana_debloat = i + 1;
                }
            }
        });
        ui.add_space(12.0);
        if self.pestana_debloat > 0 {
            self.debloat_navegador(ui, self.pestana_debloat - 1);
            return;
        }
        ui.horizontal(|ui| {
            if boton(ui, icono::REFRESCAR, "Actualizar").clicked() {
                self.cargar_apps();
            }
            ui.label(suave("Se quitan solo para tu usuario. Puedes reinstalarlas desde Microsoft Store.").size(12.5));
        });
        ui.add_space(10.0);
        let Some(inst) = self.apps.clone() else {
            ui.spinner();
            return;
        };
        ui.columns(2, |cols| {
            for (i, app) in debloat::APPS.iter().enumerate() {
                let ui = &mut cols[i % 2];
                let instalada = debloat::esta_instalada(app, &inst);
                tarjeta().show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 0.0), Layout::right_to_left(Align::Center), |ui| {
                        if instalada {
                            let b = egui::Button::new(RichText::new(format!("{}  Quitar", icono::TRASH)).color(Color32::WHITE))
                                .fill(ROJO.gamma_multiply(0.55))
                                .corner_radius(9);
                            if ui.add(b).clicked() {
                                self.confirmar = Some(Confirmar::QuitarApp(i));
                            }
                        } else {
                            pastilla(ui, &format!("{}  No instalada", icono::CHECK_CIRCLE), VERDE);
                        }
                        ui.add_space(12.0);
                        ui.with_layout(Layout::left_to_right(Align::Min), |ui| {
                            insignia(ui, icono::PACKAGE, if instalada { ROSA } else { c_suave() }, 34.0);
                            ui.add_space(4.0);
                            ui.vertical(|ui| {
                                ui.label(negrita(app.titulo).size(14.0));
                                ui.label(RichText::new(app.paquetes.join(", ")).size(11.0).monospace().color(c_tenue()));
                            });
                        });
                    });
                });
                ui.add_space(10.0);
            }
        });
    }

    /// Políticas de un navegador en 2 columnas, con "Poner todas" a la cola.
    pub(crate) fn debloat_navegador(&mut self, ui: &mut egui::Ui, i: usize) {
        let Some((nav, clave)) = catalogo::NAVEGADORES.get(i).copied() else { return };
        let lista: Vec<&'static Ajuste> = AJUSTES.iter().filter(|a| catalogo::navegador(a) == Some(nav)).collect();
        let faltan: Vec<&'static Ajuste> = lista.iter().copied().filter(|a| !self.interruptor_visible(a).0).collect();
        tarjeta().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 0.0), Layout::right_to_left(Align::Center), |ui| {
                if ui.add_enabled(!faltan.is_empty(), egui::Button::new(format!("{}  Poner las {} que faltan", icono::CHECK_CIRCLE, faltan.len())).corner_radius(9)).clicked() {
                    for a in &faltan {
                        self.cambiar_ajuste(a, true);
                    }
                }
                ui.add_space(10.0);
                ui.with_layout(Layout::left_to_right(Align::Min), |ui| {
                    insignia(ui, icono::GLOBE, CIAN, 34.0);
                    ui.vertical(|ui| {
                        ui.label(negrita(format!("Políticas de {nav}")).size(15.0));
                        ui.label(suave("Políticas oficiales del navegador. Se deshacen al apagar el interruptor o con Revertir todo.").size(12.0));
                        ui.label(RichText::new(clave).size(11.0).monospace().color(c_tenue()));
                    });
                });
            });
        });
        ui.add_space(10.0);
        ui.columns(2, |cols| {
            for (k, a) in lista.into_iter().enumerate() {
                self.tarjeta_ajuste(&mut cols[k % 2], a, icono::GLOBE, CIAN);
                cols[k % 2].add_space(10.0);
            }
        });
    }
}
