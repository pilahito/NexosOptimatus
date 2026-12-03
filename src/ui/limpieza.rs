use crate::app::*;
use crate::limpieza;
use crate::tema::{icono, *};
use eframe::egui::{self, Align, Color32, Layout, RichText, Vec2};

impl App {
    pub(crate) fn limpieza(&mut self, ui: &mut egui::Ui) {
        let total: u64 = self.zonas.iter().filter(|z| z.marcada).filter_map(|z| z.bytes).sum();
        tarjeta().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                insignia(ui, icono::BROOM, VERDE, 44.0);
                ui.vertical(|ui| {
                    ui.label(suave("Se puede liberar").size(12.5));
                    ui.label(negrita(limpieza::tamano(total)).size(26.0).color(VERDE));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let alguna = self.zonas.iter().any(|z| z.marcada);
                    let b = egui::Button::new(RichText::new(format!("{}  Limpiar seleccionado", icono::TRASH)).color(Color32::WHITE))
                        .fill(c_acento())
                        .corner_radius(9);
                    if ui.add_enabled(alguna && !self.midiendo, b).clicked() {
                        self.confirmar = Some(Confirmar::Limpiar);
                    }
                    if ui.add_enabled(!self.midiendo, egui::Button::new(format!("{}  Analizar", icono::BUSCAR))).clicked() {
                        self.medir_zonas();
                    }
                    if self.midiendo {
                        ui.spinner();
                    }
                });
            });
        });
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            for (i, g) in limpieza::GRUPOS.iter().enumerate() {
                let n = self.zonas.iter().filter(|z| z.grupo == *g).count();
                let bytes: u64 = self.zonas.iter().filter(|z| z.grupo == *g).filter_map(|z| z.bytes).sum();
                let contador = if bytes > 0 { format!("{n} · {}", limpieza::tamano(bytes)) } else { n.to_string() };
                if pildora(ui, g, Some(contador), self.pestana_limpieza == i).clicked() {
                    self.pestana_limpieza = i;
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let grupo = limpieza::GRUPOS[self.pestana_limpieza];
                if ui.button("Marcar todo").clicked() {
                    for z in self.zonas.iter_mut().filter(|z| z.grupo == grupo) {
                        z.marcada = true;
                    }
                }
                if ui.button("Desmarcar").clicked() {
                    for z in self.zonas.iter_mut().filter(|z| z.grupo == grupo) {
                        z.marcada = false;
                    }
                }
            });
        });
        ui.add_space(10.0);
        let grupo = limpieza::GRUPOS[self.pestana_limpieza];
        let max = self.zonas.iter().filter_map(|z| z.bytes).max().unwrap_or(1).max(1);
        for z in self.zonas.iter_mut().filter(|z| z.grupo == grupo) {
            tarjeta().show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.checkbox(&mut z.marcada, "");
                    ui.vertical(|ui| {
                        ui.label(negrita(z.titulo).size(14.0));
                        ui.label(suave(z.desc).size(12.5));
                        if let Some(av) = z.aviso {
                            ui.label(RichText::new(format!("{}  {av}", icono::WARNING)).size(12.0).color(AMBAR));
                        }
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        match z.bytes {
                            Some(b) => {
                                ui.label(suave(format!("{} archivos", z.archivos)).size(12.0));
                                ui.label(negrita(limpieza::tamano(b)).size(14.0));
                                ui.allocate_ui(Vec2::new(120.0, 10.0), |ui| barra(ui, b as f32 / max as f32, VERDE, 5.0));
                            }
                            None => {
                                ui.label(suave(match z.tipo {
                                    limpieza::Tipo::Componentes => "Lo calcula DISM",
                                    _ => "Se calcula al limpiar",
                                }).size(12.0));
                            }
                        }
                    });
                });
            });
            ui.add_space(8.0);
        }
    }
}
