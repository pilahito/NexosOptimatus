use crate::app::*;
use crate::tema::{icono, *};
use crate::{arranque, herramientas};
use eframe::egui::{self, Align, Layout, RichText, Vec2};

impl App {
    pub(crate) fn seccion_arranque(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if boton(ui, icono::REFRESCAR, "Actualizar").clicked() {
                self.cargar_arranque();
            }
            ui.label(suave("Desactivar no borra nada: es lo mismo que hace el Administrador de tareas.").size(12.5));
        });
        ui.add_space(10.0);
        let Some(lista) = self.arranque.clone() else {
            ui.spinner();
            return;
        };
        if lista.is_empty() {
            ui.label(suave("No hay programas de arranque en el registro."));
        }
        ui.columns(2, |cols| {
            for (i, e) in lista.into_iter().enumerate() {
                let ui = &mut cols[i % 2];
                tarjeta().show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 0.0), Layout::right_to_left(Align::Center), |ui| {
                        if interruptor(ui, e.activa, false).clicked() {
                            let activar = !e.activa;
                            {
                                let e2 = e.clone();
                                self.tarea(move |c| {
                                    match arranque::cambiar(&e2, activar) {
                                        Ok(()) => c.log(format!("Arranque: {} {}.", e2.nombre, if activar { "activado" } else { "desactivado" })),
                                        Err(er) => c.log(format!("ERROR en el arranque de {}: {er}", e2.nombre)),
                                    }
                                    c.enviar(Msg::Arranque(arranque::listar()));
                                });
                            }
                        }
                        ui.add_space(12.0);
                        ui.with_layout(Layout::left_to_right(Align::Min), |ui| {
                            insignia(ui, icono::POWER, if e.activa { VERDE } else { c_suave() }, 34.0);
                            ui.add_space(4.0);
                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    ui.label(negrita(&e.nombre).size(14.0));
                                    ui.label(RichText::new(e.origen).size(11.0).color(c_tenue()));
                                });
                                if arranque::recomendado_mantener(&e) {
                                    ui.label(RichText::new(format!("{}  Recomendado mantener", icono::WARNING)).size(12.0).color(AMBAR));
                                }
                                let mut cmd = e.comando.clone();
                                if cmd.chars().count() > 70 {
                                    cmd = cmd.chars().take(67).collect::<String>() + "…";
                                }
                                ui.label(RichText::new(cmd).size(11.0).monospace().color(c_tenue()));
                            });
                        });
                    });
                });
                ui.add_space(10.0);
            }
        });
    }

    pub(crate) fn seccion_herramientas(&mut self, ui: &mut egui::Ui) {
        ui.label(suave("Abrir muestra una herramienta de Windows sin aplicar cambios. Ejecutar inicia una tarea; consulta el resultado en Actividad.").size(12.5));
        ui.add_space(10.0);
        ui.columns(2, |cols| {
            for (i, h) in herramientas::HERRAMIENTAS.iter().enumerate() {
                let ui = &mut cols[i % 2];
                let ico = match h.accion {
                    herramientas::Accion::PuntoRestauracion => icono::HISTORIAL,
                    herramientas::Accion::Sfc | herramientas::Accion::DismReparar => icono::FIRST_AID,
                    herramientas::Accion::DismComprobar => icono::ESTETOSCOPIO,
                    herramientas::Accion::ComprobarDisco => icono::HARD_DRIVE,
                    herramientas::Accion::VaciarDns => icono::WIFI,
                    herramientas::Accion::ContadoresRendimiento => icono::TREND_UP,
                    herramientas::Accion::LiberarRam(_) => icono::MEMORY,
                    herramientas::Accion::Abrir(..) | herramientas::Accion::AbrirLocal(..) => icono::APP_WINDOW,
                };
                let corriendo = self.en_curso.contains(h.id);
                tarjeta().show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 0.0), Layout::right_to_left(Align::Center), |ui| {
                        if corriendo {
                            ui.add_sized(Vec2::new(90.0, 28.0), egui::Spinner::new());
                        } else {
                            let texto = if h.accion.es_acceso() { "Abrir" } else { "Ejecutar" };
                            if boton_primario(ui, icono::TERMINAL, texto).clicked() {
                                self.lanzar_herramienta(h);
                            }
                        }
                        ui.add_space(12.0);
                        ui.with_layout(Layout::left_to_right(Align::Min), |ui| {
                            insignia(ui, ico, c_acento(), 34.0);
                            ui.add_space(4.0);
                            ui.vertical(|ui| {
                                ui.label(negrita(h.titulo).size(14.0));
                                ui.label(suave(h.desc).size(12.5));
                                ui.label(RichText::new(format!("{}  {}", icono::HISTORIAL, h.duracion)).size(11.5).color(c_tenue()));
                                if let Some(av) = h.aviso {
                                    ui.label(RichText::new(format!("{}  {av}", icono::WARNING)).size(12.0).color(AMBAR));
                                }
                            });
                        });
                    });
                });
                ui.add_space(10.0);
            }
        });
    }

    pub(crate) fn lanzar_herramienta(&mut self, h: &'static herramientas::Herramienta) {
        self.en_curso.insert(h.id);
        self.tarea(move |c| {
            if !h.accion.es_acceso() {
                c.log(format!("{}: en marcha ({})…", h.titulo, h.duracion));
            }
            match herramientas::ejecutar_herramienta(h) {
                Ok(r) => c.log(format!("{}: {r}", h.titulo)),
                Err(e) => c.log(format!("ERROR en {}: {e}", h.titulo)),
            }
            c.enviar(Msg::HerramientaFin(h.id));
        });
    }
}
