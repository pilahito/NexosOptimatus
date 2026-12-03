use crate::app::*;
use crate::tema::{icono, *};
use crate::{diagnostico, hardware, sistema};
use eframe::egui::{self, Align, Align2, Color32, CornerRadius, FontId, Layout, Pos2, RichText, Sense, Stroke, Vec2};

impl App {
    pub(crate) fn info(&mut self, ui: &mut egui::Ui) {
        self.tarjeta_sugerencias(ui);
        ui.add_space(12.0);
        // Acciones arriba a la derecha y pestañas debajo: así no se pisan en ventanas estrechas.
        ui.horizontal(|ui| {
            ui.label(RichText::new("HARDWARE Y SISTEMA").size(10.5).color(c_tenue()));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if boton_primario(ui, icono::FILE_HTML, "Exportar HTML").clicked() {
                    self.exportar_informe();
                }
                if let Some(hw) = &self.hw {
                    if boton(ui, icono::LISTA, "Copiar informe").on_hover_text("Copia todo el hardware como texto para pegarlo en un foro o en Discord").clicked() {
                        ui.ctx().copy_text(hardware::texto(hw));
                        self.canal.log("Informe de hardware copiado al portapapeles.");
                    }
                }
                if boton(ui, icono::REFRESCAR, "Actualizar").clicked() {
                    self.hw = None;
                    self.diag = None;
                    self.tarea(|c| c.enviar(Msg::Hardware(hardware::recoger())));
                    self.tarea(|c| c.enviar(Msg::Diag(Box::new(diagnostico::recoger(sistema::es_admin())))));
                }
            });
        });
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            for (i, n) in std::iter::once("Resumen").chain(hardware::ORDEN).enumerate() {
                let grupos = if i == 0 { None } else { self.hw.as_ref().and_then(|h| h.get(i - 1)).map(|s| s.grupos.len().to_string()) };
                if pildora(ui, n, grupos, self.pestana_info == i).clicked() {
                    self.pestana_info = i;
                }
            }
        });
        ui.add_space(12.0);
        if self.pestana_info == 0 {
            self.info_resumen(ui);
            return;
        }
        let Some(hw) = &self.hw else {
            ui.spinner();
            return;
        };
        let Some(sec) = hw.get(self.pestana_info - 1) else { return };
        if sec.grupos.is_empty() {
            ui.label(suave("Windows no devolvió datos para esta sección."));
            return;
        }
        let ico = match sec.nombre.as_str() {
            "Procesador" => icono::CPU,
            "Gráfica" => icono::GRAPHICS_CARD,
            "Memoria" => icono::MEMORY,
            "Placa base" => icono::STACK,
            "Almacenamiento" => icono::HARD_DRIVES,
            "Red" => icono::GLOBE,
            _ => icono::WINDOWS,
        };
        let grupos: Vec<hardware::Grupo> = sec.grupos.clone();
        if sec.nombre == "Memoria" {
            let ranuras = hardware::ranuras(sec);
            dibujar_ranuras(ui, &ranuras);
            ui.add_space(12.0);
        }
        ui.columns(2, |cols| {
            for (i, g) in grupos.iter().enumerate() {
                let ui = &mut cols[i % 2];
                tarjeta().show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.horizontal(|ui| {
                        insignia(ui, ico, c_acento(), 30.0);
                        ui.label(negrita(&g.titulo).size(14.5));
                    });
                    ui.add_space(6.0);
                    for (k, v) in &g.filas {
                        fila(ui, k, v);
                    }
                });
                ui.add_space(10.0);
            }
        });
    }

    /// Tarjeta de avisos accionables (Modo juego, plan de energía, RAM, disco…).
    pub(crate) fn tarjeta_sugerencias(&mut self, ui: &mut egui::Ui) {
        let lista = diagnostico::sugerencias(&self.datos_sugerencias());
        let mut pulsada = None;
        tarjeta().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                let (ico, color) = if lista.is_empty() { (icono::CHECK_CIRCLE, VERDE) } else { (icono::SPARKLE, AMBAR) };
                insignia(ui, ico, color, 32.0);
                ui.vertical(|ui| {
                    ui.label(negrita("Sugerencias rápidas").size(15.0));
                    ui.label(
                        suave(if lista.is_empty() {
                            "Todo en orden: no hay nada importante que mejorar ahora mismo.".to_string()
                        } else {
                            format!("{} cosas que puedes mejorar con un clic", lista.len())
                        })
                        .size(12.5),
                    );
                });
            });
            for (i, s) in lista.iter().enumerate() {
                ui.add_space(6.0);
                separador(ui);
                ui.add_space(4.0);
                ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 0.0), Layout::right_to_left(Align::Center), |ui| {
                    if boton_primario(ui, "", s.boton).clicked() {
                        pulsada = Some(i);
                    }
                    ui.add_space(10.0);
                    ui.with_layout(Layout::left_to_right(Align::Min), |ui| {
                        ui.label(RichText::new(icono::WARNING).size(16.0).color(AMBAR));
                        ui.vertical(|ui| {
                            ui.label(negrita(s.titulo).size(13.5));
                            ui.label(suave(&s.desc).size(12.0));
                        });
                    });
                });
            }
        });
        if let Some(i) = pulsada {
            self.ejecutar_sugerencia(lista[i].accion);
        }
    }

    pub(crate) fn info_resumen(&mut self, ui: &mut egui::Ui) {
        let Some(d) = self.diag.clone() else {
            ui.spinner();
            return;
        };
        ui.columns(2, |cols| {
            tarjeta().show(&mut cols[0], |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    insignia(ui, icono::APP_WINDOW, c_acento(), 30.0);
                    ui.label(negrita("Equipo").size(15.0));
                });
                ui.add_space(6.0);
                fila(ui, "Windows", &d.so);
                fila(ui, "CPU", &d.cpu);
                fila(ui, "GPU", &d.gpu);
                fila(ui, "RAM", &format!("{:.1} GB ({} % en uso)", d.ram_total_gb, d.ram_uso_pct()));
                fila(ui, "Plan de energía", d.plan_energia.split('(').nth(1).unwrap_or("—").trim_end_matches(')'));
                fila(ui, "Modo juego", &d.modo_juego);
                ui.add_space(8.0);
                ui.label(negrita("Discos").size(13.5));
                for disco in &d.discos {
                    ui.label(suave(format!("{}  {disco}", icono::HARD_DRIVE)).size(12.5));
                }
            });
            tarjeta().show(&mut cols[1], |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    insignia(ui, icono::GAME_CONTROLLER, VIOLETA, 30.0);
                    ui.label(negrita("Juegos detectados").size(15.0));
                });
                ui.add_space(6.0);
                if d.juegos.is_empty() {
                    ui.label(suave("Ninguno"));
                }
                for j in &d.juegos {
                    ui.label(RichText::new(j).size(12.5));
                }
            });
        });
    }
}

/// Dibuja las ranuras DIMM como módulos de memoria: ocupadas en color, vacías punteadas.
pub(crate) fn dibujar_ranuras(ui: &mut egui::Ui, ranuras: &[hardware::Ranura]) {
    tarjeta().show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            insignia(ui, icono::MEMORY, VIOLETA, 30.0);
            ui.vertical(|ui| {
                ui.label(negrita("Ranuras de memoria").size(15.0));
                let usadas = ranuras.iter().filter(|r| r.modulo.is_some()).count();
                ui.label(suave(format!("{usadas} ocupadas de {}", ranuras.len())).size(12.5));
            });
        });
        ui.add_space(10.0);
        if ranuras.is_empty() {
            ui.label(suave("Windows no informó de las ranuras."));
            return;
        }
        let n = ranuras.len() as f32;
        let hueco = 12.0;
        let ancho = ((ui.available_width() - hueco * (n - 1.0)) / n).min(220.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = hueco;
            for r in ranuras {
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(ancho, 96.0), Sense::hover());
                let p = ui.painter();
                let modulo = egui::Rect::from_min_size(rect.min, Vec2::new(ancho, 60.0));
                match &r.modulo {
                    Some(_) => {
                        p.rect_filled(modulo, CornerRadius::same(6), Color32::from_rgb(30, 34, 58));
                        p.rect_stroke(modulo, CornerRadius::same(6), Stroke::new(1.0, VIOLETA.gamma_multiply(0.7)), egui::StrokeKind::Inside);
                        // chips de memoria
                        let chips = 6;
                        let w = (ancho - 20.0) / chips as f32;
                        for c in 0..chips {
                            let x = modulo.left() + 10.0 + c as f32 * w;
                            let chip = egui::Rect::from_min_size(Pos2::new(x + 2.0, modulo.top() + 12.0), Vec2::new(w - 4.0, 24.0));
                            p.rect_filled(chip, CornerRadius::same(2), VIOLETA.gamma_multiply(0.55));
                        }
                        // contactos dorados
                        let contactos = egui::Rect::from_min_size(Pos2::new(modulo.left() + 6.0, modulo.bottom() - 9.0), Vec2::new(ancho - 12.0, 5.0));
                        p.rect_filled(contactos, CornerRadius::same(1), AMBAR.gamma_multiply(0.8));
                    }
                    None => {
                        p.rect_stroke(modulo, CornerRadius::same(6), Stroke::new(1.0, c_borde()), egui::StrokeKind::Inside);
                        p.text(modulo.center(), Align2::CENTER_CENTER, "Vacía", FontId::proportional(12.0), c_tenue());
                    }
                }
                p.text(Pos2::new(rect.left(), modulo.bottom() + 8.0), Align2::LEFT_TOP, &r.nombre, FontId::proportional(12.5), c_texto());
                if let Some(m) = &r.modulo {
                    let corto: String = m.chars().take((ancho / 6.5) as usize).collect();
                    p.text(Pos2::new(rect.left(), modulo.bottom() + 24.0), Align2::LEFT_TOP, corto, FontId::proportional(11.0), c_suave());
                    resp.on_hover_text(m);
                }
            }
        });
    });
}
