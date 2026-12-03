use crate::app::*;
use crate::tema::{icono, *};
use crate::{compresion, juegos, limpieza, perfiles};
use eframe::egui::{self, Align, Color32, Layout, RichText, Vec2};
use std::path::PathBuf;
use super::*;

impl App {
    pub(crate) fn recibir_arrastradas(&mut self, ctx: &egui::Context) {
        let soltadas: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
        let mut alguna = false;
        for r in soltadas.into_iter().filter(|r| r.is_dir()) {
            alguna |= self.anadir_carpeta(r);
        }
        if alguna {
            self.sec = Seccion::Compresion;
        }
    }

    /// Añade una carpeta a la lista de Compresión. Devuelve si se añadió.
    pub(crate) fn anadir_carpeta(&mut self, r: PathBuf) -> bool {
        if let Err(e) = compresion::ruta_permitida(&r) {
            self.canal.log(format!("Compresión: {} — {e}", r.display()));
            return false;
        }
        if self.comp_carpetas.contains(&r) {
            return false;
        }
        self.comp_carpetas.push(r.clone());
        compresion::guardar_carpetas(&self.comp_carpetas);
        self.analizar_carpeta(r);
        true
    }

    pub(crate) fn analizar_carpeta(&mut self, r: PathBuf) {
        if !self.comp_analizando.insert(r.clone()) {
            return;
        }
        self.tarea(move |c| {
            let a = compresion::analizar(&r);
            c.enviar(Msg::CompAnalisis(r, a));
        });
    }

    pub(crate) fn comprimir_carpeta(&mut self, r: PathBuf, nombre: String) {
        let alg = self.comp_alg;
        let exes: Vec<String> = self
            .juegos
            .iter()
            .flatten()
            .filter(|j| j.carpeta.as_ref() == Some(&r))
            .flat_map(|j| j.exes.iter().map(|e| perfiles::nombre_exe(e)))
            .collect();
        self.comp_trabajo.insert(r.clone(), ("Comprimiendo", 0));
        self.tarea(move |c| {
            if let Some(e) = exes.iter().find(|e| perfiles::en_ejecucion(e)) {
                c.log(format!("Compresión de {nombre} cancelada: {e} está abierto. Ciérralo y vuelve a intentarlo."));
                c.enviar(Msg::CompFin(r));
                return;
            }
            let antes = compresion::analizar(&r);
            c.log(format!("Comprimiendo {nombre} con {} ({} archivos)…", alg.nombre(), antes.archivos));
            let rr = r.clone();
            let res = compresion::comprimir(&r, alg, &mut |n| c.enviar(Msg::CompProgreso(rr.clone(), n)));
            let despues = compresion::analizar(&r);
            match res {
                Ok(()) => c.log(format!(
                    "{nombre}: {} → {} en disco. Ahorro: {} ({:.0} %).",
                    limpieza::tamano(antes.en_disco),
                    limpieza::tamano(despues.en_disco),
                    limpieza::tamano(antes.en_disco.saturating_sub(despues.en_disco)),
                    despues.porcentaje() * 100.0
                )),
                Err(e) => c.log(format!("ERROR al comprimir {nombre}: {e}")),
            }
            c.enviar(Msg::CompAnalisis(r.clone(), despues));
            c.enviar(Msg::CompFin(r));
        });
    }

    pub(crate) fn descomprimir_carpeta(&mut self, r: PathBuf, nombre: String) {
        self.comp_trabajo.insert(r.clone(), ("Descomprimiendo", 0));
        self.tarea(move |c| {
            c.log(format!("Descomprimiendo {nombre}…"));
            let rr = r.clone();
            let res = compresion::descomprimir(&r, &mut |n| c.enviar(Msg::CompProgreso(rr.clone(), n)));
            let despues = compresion::analizar(&r);
            match res {
                Ok(()) => c.log(format!("{nombre}: descomprimido, ocupa {} en disco.", limpieza::tamano(despues.en_disco))),
                Err(e) => c.log(format!("ERROR al descomprimir {nombre}: {e}")),
            }
            c.enviar(Msg::CompAnalisis(r.clone(), despues));
            c.enviar(Msg::CompFin(r));
        });
    }

    pub(crate) fn seccion_compresion(&mut self, ui: &mut egui::Ui) {
        // Lista: juegos detectados con carpeta + carpetas añadidas a mano.
        let mut objetivos: Vec<(String, PathBuf, Option<juegos::Juego>)> = Vec::new();
        for j in self.juegos.iter().flatten() {
            if let Some(c) = &j.carpeta {
                if !objetivos.iter().any(|o| &o.1 == c) {
                    objetivos.push((j.nombre.clone(), c.clone(), Some(j.clone())));
                }
            }
        }
        for c in &self.comp_carpetas {
            if !objetivos.iter().any(|o| &o.1 == c) {
                let n = c.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| c.display().to_string());
                objetivos.push((n, c.clone(), None));
            }
        }

        let ahorro: u64 = objetivos.iter().filter_map(|o| self.comp_info.get(&o.1)).map(|a| a.ahorro()).sum();
        let analizados: Vec<compresion::Analisis> = objetivos.iter().filter_map(|o| self.comp_info.get(&o.1).copied()).collect();
        let total_disco: u64 = analizados.iter().map(|a| a.en_disco).sum();
        let ocupado = !self.comp_trabajo.is_empty();

        tarjeta().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                insignia(ui, icono::ARCHIVO_ZIP, VERDE, 44.0);
                ui.vertical(|ui| {
                    ui.label(suave("Espacio ahorrado").size(12.5));
                    ui.label(negrita(limpieza::tamano(ahorro)).size(26.0).color(VERDE));
                    ui.label(suave(format!("{} carpetas analizadas · {} en disco", analizados.len(), limpieza::tamano(total_disco))).size(11.5));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.add_enabled(self.comp_analizando.is_empty(), egui::Button::new(format!("{}  Analizar todo", icono::BUSCAR))).clicked() {
                        for o in &objetivos {
                            self.analizar_carpeta(o.1.clone());
                        }
                    }
                    if !self.comp_analizando.is_empty() {
                        ui.spinner();
                    }
                });
            });
            ui.add_space(10.0);
            separador(ui);
            ui.add_space(6.0);
            ui.label(RichText::new("ALGORITMO").size(10.5).color(c_tenue()));
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                for alg in compresion::Algoritmo::TODOS {
                    if pildora(ui, alg.nombre(), None, self.comp_alg == alg).clicked() {
                        self.comp_alg = alg;
                    }
                }
            });
            ui.label(suave(self.comp_alg.desc()).size(12.0));
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!(
                    "{}  Las actualizaciones de Steam o Epic descomprimen los archivos que cambian: vuelve a comprimir después de actualizar.",
                    icono::INFO
                ))
                .size(11.5)
                .color(c_tenue()),
            );
        });
        ui.add_space(10.0);

        // Añadir carpeta
        tarjeta().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(icono::CARPETA_MAS).size(18.0).color(c_acento()));
                let ancho = ui.available_width() - 120.0;
                let resp = ui.add_sized(
                    Vec2::new(ancho.max(120.0), 28.0),
                    egui::TextEdit::singleline(&mut self.comp_ruta).hint_text("Pega la ruta de una carpeta, o arrástrala a la ventana"),
                );
                let intro = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if (boton(ui, icono::CARPETA_MAS, "Añadir").clicked() || intro) && !self.comp_ruta.trim().is_empty() {
                    let r = PathBuf::from(self.comp_ruta.trim().trim_matches('"'));
                    if self.anadir_carpeta(r) {
                        self.comp_ruta.clear();
                    }
                }
            });
        });
        ui.add_space(10.0);

        if self.juegos.is_none() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(suave("Buscando juegos…"));
            });
        }

        let mut accion: Option<(u8, PathBuf, String)> = None;
        for (nombre, ruta, juego) in &objetivos {
            let info = self.comp_info.get(ruta).copied();
            let trabajo = self.comp_trabajo.get(ruta).copied();
            let analizando = self.comp_analizando.contains(ruta);
            tarjeta().show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    match juego {
                        Some(j) if j.portada.is_some() => {
                            miniatura(ui, j, Vec2::new(40.0, 56.0));
                        }
                        Some(_) => insignia(ui, icono::GAME_CONTROLLER, c_acento(), 40.0),
                        None => insignia(ui, icono::CARPETA, AMBAR, 40.0),
                    }
                    ui.add_space(4.0);
                    ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 0.0), Layout::right_to_left(Align::Center), |ui| {
                        if trabajo.is_some() || analizando {
                            ui.add_sized(Vec2::new(40.0, 28.0), egui::Spinner::new());
                        } else {
                            if juego.is_none() && boton(ui, icono::CERRAR, "").on_hover_text("Quitar de la lista").clicked() {
                                accion = Some((3, ruta.clone(), nombre.clone()));
                            }
                            let hay_comprimidos = info.is_none_or(|a| a.comprimidos > 0);
                            if ui
                                .add_enabled(!ocupado && hay_comprimidos, egui::Button::new(format!("{}  Descomprimir", icono::DESHACER)).corner_radius(9))
                                .clicked()
                            {
                                accion = Some((2, ruta.clone(), nombre.clone()));
                            }
                            let b = egui::Button::new(RichText::new(format!("{}  Comprimir", icono::ARCHIVO_ZIP)).color(Color32::WHITE)).fill(c_acento()).corner_radius(9);
                            if ui.add_enabled(!ocupado, b).clicked() {
                                accion = Some((1, ruta.clone(), nombre.clone()));
                            }
                            if boton(ui, icono::BUSCAR, "").on_hover_text("Analizar").clicked() {
                                accion = Some((0, ruta.clone(), nombre.clone()));
                            }
                        }
                        ui.add_space(10.0);
                        ui.with_layout(Layout::left_to_right(Align::Min), |ui| {
                            ui.vertical(|ui| {
                                ui.label(negrita(nombre).size(14.0));
                                ui.label(suave(recortar(&ruta.display().to_string(), 70)).size(11.5));
                                ui.add_space(2.0);
                                if let Some((op, n)) = trabajo {
                                    let total = info.map(|a| a.archivos).unwrap_or(0);
                                    let frac = if total > 0 { (n as f32 / total as f32).min(0.98) } else { 0.0 };
                                    ui.allocate_ui(Vec2::new(ui.available_width().min(380.0), 10.0), |ui| barra(ui, frac, c_acento(), 5.0));
                                    let txt = if total > 0 { format!("{op}… {n} de {total} archivos") } else { format!("{op}…") };
                                    ui.label(RichText::new(txt).size(11.5).color(c_acento()));
                                } else if let Some(a) = info {
                                    let pct = a.porcentaje();
                                    ui.allocate_ui(Vec2::new(ui.available_width().min(380.0), 10.0), |ui| barra(ui, 1.0 - pct, if pct > 0.02 { VERDE } else { c_suave() }, 5.0));
                                    let txt = if pct > 0.02 {
                                        format!(
                                            "{} → {} en disco · ahorras {} ({:.0} %)",
                                            limpieza::tamano(a.bytes),
                                            limpieza::tamano(a.en_disco),
                                            limpieza::tamano(a.ahorro()),
                                            pct * 100.0
                                        )
                                    } else {
                                        format!("{} · {} archivos · sin comprimir", limpieza::tamano(a.bytes), a.archivos)
                                    };
                                    ui.label(RichText::new(txt).size(11.5).color(if pct > 0.02 { VERDE } else { c_suave() }));
                                } else if !analizando {
                                    ui.label(RichText::new("Pulsa la lupa para ver cuánto ocupa").size(11.5).color(c_tenue()));
                                }
                            });
                        });
                    });
                });
            });
            ui.add_space(8.0);
        }
        if objetivos.is_empty() && self.juegos.is_some() {
            ui.label(suave("No hay carpetas todavía. Añade una arriba o arrástrala a la ventana."));
        }

        match accion {
            Some((0, r, _)) => self.analizar_carpeta(r),
            Some((1, r, n)) => self.confirmar = Some(Confirmar::Comprimir(r, n)),
            Some((2, r, n)) => self.descomprimir_carpeta(r, n),
            Some((3, r, _)) => {
                self.comp_carpetas.retain(|c| c != &r);
                self.comp_info.remove(&r);
                compresion::guardar_carpetas(&self.comp_carpetas);
            }
            _ => {}
        }
    }
}
