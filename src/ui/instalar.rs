use crate::app::*;
use crate::apps_winget::{App as Programa, APPS, CATEGORIAS, PROYECTOS_LIBRES};
use crate::tema::{icono, *};
use crate::winget;
use eframe::egui::{self, Align, Color32, Frame, Layout, RichText, Stroke, Vec2};

impl App {
    /// Comprueba winget y qué apps del catálogo están instaladas (en segundo plano).
    pub(crate) fn cargar_winget(&mut self) {
        self.winget = None;
        self.apps_instaladas = None;
        self.tarea(|c| {
            let v = winget::version();
            let ids = if v.is_some() { winget::instalados() } else { Default::default() };
            c.enviar(Msg::Winget(v, ids));
        });
    }

    pub(crate) fn app_instalada(&self, a: &Programa) -> bool {
        self.apps_instaladas.as_ref().is_some_and(|s| s.contains(&winget::id_export(a.id)))
    }

    /// Instala en lote las apps marcadas, una detrás de otra.
    pub(crate) fn instalar_apps(&mut self) {
        let mut ids: Vec<&'static str> = self.apps_sel.drain().collect();
        ids.sort_unstable();
        if ids.is_empty() {
            return;
        }
        let total = ids.len();
        self.lote = Some((0, total));
        self.tarea(move |c| {
            for (i, id) in ids.iter().enumerate() {
                let nombre = APPS.iter().find(|a| a.id == *id).map(|a| a.nombre).unwrap_or(id);
                c.enviar(Msg::WingetActual(Some(id)));
                c.log(format!("Instalando {nombre}…"));
                match winget::instalar(id) {
                    Ok(m) => c.log(format!("{nombre}: {m}")),
                    Err(e) => c.log(format!("ERROR al instalar {nombre}: {e}")),
                }
                c.enviar(Msg::LoteAvance(i + 1, total));
            }
            c.enviar(Msg::WingetActual(None));
            c.log("Comprobando qué quedó instalado…");
            c.enviar(Msg::Winget(winget::version(), winget::instalados()));
            c.enviar(Msg::LoteFin);
        });
    }

    pub(crate) fn desinstalar_app(&mut self, id: &'static str) {
        self.tarea(move |c| {
            let nombre = APPS.iter().find(|a| a.id == id).map(|a| a.nombre).unwrap_or(id);
            c.enviar(Msg::WingetActual(Some(id)));
            c.log(format!("Desinstalando {nombre}…"));
            match winget::desinstalar(id) {
                Ok(m) => c.log(format!("{nombre}: {m}")),
                Err(e) => c.log(format!("ERROR al desinstalar {nombre}: {e}")),
            }
            c.enviar(Msg::WingetActual(None));
            c.enviar(Msg::Winget(winget::version(), winget::instalados()));
        });
    }

    pub(crate) fn actualizar_app(&mut self, id: &'static str) {
        let Some(app) = APPS.iter().find(|a| a.id == id) else { return };
        if self.lote.is_some() || self.app_actual.is_some() || !self.app_instalada(app)
            || !matches!(self.winget, Some(Some(_))) {
            return;
        }
        self.app_actual = Some(id);
        self.tarea(move |c| {
            c.log(format!("Comprobando actualización de {} con WinGet…", app.nombre));
            match winget::actualizar_app(id) {
                Ok(m) => c.log(format!("{}: {m}", app.nombre)),
                Err(e) => c.log(format!("WinGet no actualizó {}: {e}", app.nombre)),
            }
            c.enviar(Msg::Winget(winget::version(), winget::instalados()));
            c.enviar(Msg::WingetActual(None));
        });
    }

    pub(crate) fn actualizar_apps(&mut self) {
        self.tarea(|c| {
            c.log("Actualizando todas las apps con winget… puede tardar varios minutos.");
            match winget::actualizar_todo() {
                Ok(m) => c.log(format!("Actualización terminada: {m}")),
                Err(e) => c.log(format!("ERROR al actualizar: {e}")),
            }
        });
    }

    fn seccion_proyectos_libres(ui: &mut egui::Ui) {
        ui.label(negrita("Tienda de código abierto").size(21.0));
        ui.label(suave("Selección de App Modders y utilidades. Los enlaces se abren en tu navegador al pulsarlos; Nexos no instala ni modifica estas apps.").size(12.5));
        ui.add_space(12.0);
        let n = if ui.available_width() >= 640.0 { 2 } else { 1 };
        ui.columns(n, |cols| {
            for (i, p) in PROYECTOS_LIBRES.iter().enumerate() {
                let col = &mut cols[i % n];
                tarjeta().show(col, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.horizontal(|ui| {
                        insignia(ui, icono::CODIGO, c_acento(), 34.0);
                        ui.vertical(|ui| {
                            ui.label(negrita(p.nombre).size(16.0));
                            ui.label(suave(p.tipo).size(11.5));
                        });
                    });
                    ui.add_space(6.0);
                    ui.label(suave(p.descripcion).size(13.0));
                    if p.nombre == "PowerToys" {
                        ui.add_space(6.0);
                        ui.add(egui::Image::from_bytes(
                            "bytes://powertoys-fancyzones.jpg",
                            &include_bytes!("../../assets/tienda/powertoys-fancyzones.jpg")[..],
                        ).max_width(ui.available_width().min(325.0)).corner_radius(6));
                        ui.label(suave("FancyZones · Microsoft Learn · CC BY 4.0").size(10.0));
                    }
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.hyperlink_to("Web oficial ↗", p.oficial).on_hover_text(p.oficial);
                        if let Some((etiqueta, url)) = p.vista {
                            ui.hyperlink_to(etiqueta, url).on_hover_text(url);
                        }
                    });
                });
                col.add_space(8.0);
            }
        });
    }

    pub(crate) fn seccion_instalar(&mut self, ui: &mut egui::Ui) {
        let vista_id = ui.make_persistent_id("tienda-vista-proyectos");
        let mut proyectos = ui.data_mut(|d| d.get_temp::<bool>(vista_id)).unwrap_or(false);
        ui.horizontal_wrapped(|ui| {
            if pildora(ui, "Catálogo WinGet", None, !proyectos).clicked() {
                proyectos = false;
            }
            if pildora(ui, "Tienda de código abierto", None, proyectos).clicked() {
                proyectos = true;
            }
        });
        ui.data_mut(|d| d.insert_temp(vista_id, proyectos));
        ui.add_space(10.0);
        if proyectos {
            Self::seccion_proyectos_libres(ui);
            return;
        }
        let ocupado = self.lote.is_some() || self.app_actual.is_some();
        // ---- Cabecera: estado de winget y acciones ----
        tarjeta().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 0.0), Layout::right_to_left(Align::Center), |ui| {
                let n = self.apps_sel.len();
                let listo = matches!(self.winget, Some(Some(_)));
                let b = egui::Button::new(RichText::new(format!("{}  Instalar ({n})", icono::DESCARGA)).color(Color32::WHITE)).fill(c_acento()).corner_radius(9);
                if ui.add_enabled(listo && n > 0 && !ocupado, b).clicked() {
                    self.confirmar = Some(Confirmar::InstalarApps);
                }
                if n > 0 && ui.add(egui::Button::new(RichText::new("Quitar selección").color(c_suave())).frame(false)).clicked() {
                    self.apps_sel.clear();
                }
                if ui.add_enabled(listo && !ocupado, egui::Button::new(format!("{}  Actualizar todo", icono::ACTUALIZAR)).corner_radius(9)).clicked() {
                    self.confirmar = Some(Confirmar::ActualizarApps);
                }
                if ui.add_enabled(!ocupado, egui::Button::new(format!("{}  Recargar", icono::REFRESCAR)).corner_radius(9)).clicked() {
                    self.cargar_winget();
                }
                ui.add_space(10.0);
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    insignia(ui, icono::TIENDA, c_acento(), 40.0);
                    ui.vertical(|ui| {
                        match &self.winget {
                            None => {
                                ui.horizontal(|ui| {
                                    ui.spinner();
                                    ui.label(suave("Comprobando winget y las apps instaladas…"));
                                });
                            }
                            Some(None) => {
                                ui.label(negrita("winget no está disponible").size(15.0).color(AMBAR));
                                ui.label(suave("Instala o actualiza «Instalador de aplicación» (App Installer) desde Microsoft Store.").size(12.0));
                            }
                            Some(Some(v)) => {
                                let inst = APPS.iter().filter(|a| self.app_instalada(a)).count();
                                ui.label(negrita(format!("winget {v}")).size(15.0));
                                ui.label(suave(format!("{} apps en el catálogo · {inst} ya instaladas · lista de WinUtil (MIT)", APPS.len())).size(12.0));
                            }
                        }
                    });
                });
            });
        });
        ui.add_space(10.0);

        // ---- Buscador y categorías ----
        ui.horizontal(|ui| {
            Frame::new().fill(c_tarjeta()).stroke(Stroke::new(1.0, c_borde())).corner_radius(9).inner_margin(egui::Margin::symmetric(10, 4)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(icono::BUSCAR).color(c_tenue()));
                    ui.add(egui::TextEdit::singleline(&mut self.apps_filtro).hint_text("Buscar app…").frame(Frame::NONE).align(egui::Align2::LEFT_CENTER).desired_width(200.0));
                });
            });
        });
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            if pildora(ui, "Todas", Some(APPS.len().to_string()), self.apps_cat == 0).clicked() {
                self.apps_cat = 0;
            }
            for (i, c) in CATEGORIAS.iter().enumerate() {
                let n = APPS.iter().filter(|a| a.cat == *c).count();
                if pildora(ui, c, Some(n.to_string()), self.apps_cat == i + 1).clicked() {
                    self.apps_cat = i + 1;
                }
            }
            let inst = APPS.iter().filter(|a| self.app_instalada(a)).count();
            if pildora(ui, &format!("{}  Instaladas", icono::CHECK_CIRCLE), Some(inst.to_string()), self.apps_cat == CATEGORIAS.len() + 1).clicked() {
                self.apps_cat = CATEGORIAS.len() + 1;
            }
        });
        ui.add_space(10.0);

        // ---- Rejilla de apps ----
        let f = self.apps_filtro.trim().to_lowercase();
        let cat = self.apps_cat;
        let lista: Vec<&'static Programa> = APPS
            .iter()
            .filter(|a| match cat {
                0 => true,
                n if n <= CATEGORIAS.len() => a.cat == CATEGORIAS[n - 1],
                _ => self.app_instalada(a),
            })
            .filter(|a| f.is_empty() || a.nombre.to_lowercase().contains(&f) || a.id.to_lowercase().contains(&f) || a.desc.to_lowercase().contains(&f) || a.desc_es.to_lowercase().contains(&f))
            .collect();
        if lista.is_empty() {
            ui.label(suave("Ninguna app coincide."));
            return;
        }
        let mut seleccionar = None;
        let mut confirmar = None;
        ui.columns(3, |cols| {
            for (i, a) in lista.iter().enumerate() {
                let col = &mut cols[i % 3];
                let instalada = self.app_instalada(a);
                let marcada = self.apps_sel.contains(a.id);
                let trabajando = self.app_actual == Some(a.id);
                let borde = if marcada { c_acento().gamma_multiply(0.8) } else { c_borde() };
                let r = Frame::new()
                    .fill(if marcada { c_resaltado() } else { c_tarjeta() })
                    .stroke(Stroke::new(1.0, borde))
                    .corner_radius(10)
                    .inner_margin(egui::Margin::symmetric(12, 9))
                    .show(col, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 0.0), Layout::right_to_left(Align::Center), |ui| {
                            if trabajando {
                                ui.spinner();
                            } else if instalada {
                                if ui.add_enabled(!ocupado, egui::Button::new(RichText::new(icono::TRASH).color(c_tenue())).frame(false)).on_hover_text("Desinstalar").clicked() {
                                    confirmar = Some(Confirmar::DesinstalarApp(a.id));
                                }
                                let actualizar = egui::Button::new(RichText::new(icono::ACTUALIZAR).color(c_acento())).frame(false);
                                if ui.add_enabled(!ocupado && matches!(self.winget, Some(Some(_))), actualizar)
                                    .on_hover_text("Buscar e instalar actualización de esta app").clicked()
                                {
                                    confirmar = Some(Confirmar::ActualizarApp(a.id));
                                }
                                pastilla(ui, "Instalada", VERDE);
                            } else {
                                let ico = if marcada { icono::CHECK_CIRCLE } else { "○" };
                                ui.label(RichText::new(ico).size(16.0).color(if marcada { c_acento() } else { c_tenue() }));
                            }
                            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                ui.vertical(|ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(negrita(a.nombre).size(13.5)).on_hover_text(format!("{}\n\n{}", a.descripcion(), a.web));
                                        if a.libre {
                                            ui.label(RichText::new(icono::CODIGO).size(12.0).color(VERDE)).on_hover_text("Código abierto");
                                        }
                                    });
                                    ui.add(egui::Label::new(RichText::new(format!("{} · {}", a.cat, a.id)).monospace().size(10.5).color(c_tenue())).truncate())
                                        .on_hover_text(a.id);
                                });
                            });
                        });
                    });
                if !instalada && !trabajando {
                    let resp = col.interact(r.response.rect, egui::Id::unique(("app-winget", a.id)), egui::Sense::click());
                    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        seleccionar = Some(a.id);
                    }
                }
                col.add_space(6.0);
            }
        });
        if let Some(id) = seleccionar {
            if !self.apps_sel.remove(id) {
                self.apps_sel.insert(id);
            }
        }
        if confirmar.is_some() {
            self.confirmar = confirmar;
        }
    }
}
