use crate::app::*;
use crate::i18n::{t, tf};
use crate::motor;
use crate::catalogo::{Ajuste, Categoria, Preset, AJUSTES};
use crate::motor::Cambio;
use crate::tema::{icono, *};
use eframe::egui::{self, Align, Color32, Frame, Layout, RichText, Stroke, Vec2};

impl App {
    /// Modo en el que está el equipo: el más alto cuyos ajustes están todos puestos.
    pub(crate) fn modo_actual(&self) -> Option<Preset> {
        Preset::MODOS.iter().rev().copied().find(|m| {
            let lista: Vec<&Ajuste> = AJUSTES.iter().filter(|a| en_preset(a, *m)).collect();
            !lista.is_empty() && lista.iter().all(|a| self.estados.get(a.id) == Some(&Estado::Activo))
        })
    }

    pub(crate) fn presets(&mut self, ui: &mut egui::Ui) {
        let actual = self.modo_actual();
        let hay_cambios = !motor::leer_diario().is_empty();
        // ---- Tarjetas de modo ----
        let modos = std::iter::once(Preset::Ninguno).chain(Preset::MODOS);
        ui.columns(5, |cols| {
            for (col, m) in cols.iter_mut().zip(modos) {
                let info = info_modo(m);
                let sel = self.modo_sel == m;
                let es_actual = match m {
                    Preset::Ninguno => actual.is_none() && !hay_cambios,
                    _ => actual == Some(m),
                };
                let marco = tarjeta()
                    .fill(if sel { info.color.gamma_multiply(0.14) } else { c_tarjeta() })
                    .stroke(Stroke::new(1.0, if sel { info.color.gamma_multiply(0.9) } else { c_borde() }));
                let r = marco.show(col, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.set_min_height(140.0);
                    ui.horizontal(|ui| {
                        insignia(ui, info.icono, info.color, 32.0);
                        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                            if es_actual {
                                pastilla(ui, t("Actual"), VERDE);
                            } else if m == Preset::Equilibrado {
                                pastilla(ui, t("Recomendado"), c_acento());
                            }
                        });
                    });
                    ui.add_space(6.0);
                    ui.label(RichText::new(info.codigo).monospace().size(11.0).color(info.color));
                    ui.with_layout(Layout::top_down(Align::Min), |ui| {
                        ui.label(negrita(t(info.nombre)).size(15.0))
                    });
                    ui.with_layout(Layout::top_down(Align::Min), |ui| ui.label(suave(t(info.corto)).size(11.5)));
                    ui.add_space(6.0);
                    // Nivel de impacto: 5 puntos
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 3.0;
                        for k in 0..5 {
                            let (rr, _) = ui.allocate_exact_size(Vec2::new(14.0, 4.0), egui::Sense::hover());
                            ui.painter().rect_filled(rr, 2, if k <= info.nivel { info.color } else { c_borde() });
                        }
                    });
                    ui.add_space(6.0);
                    let n = AJUSTES.iter().filter(|a| en_preset(a, m)).count();
                    ui.label(RichText::new(tf("{} ajustes", &[&if m == Preset::Ninguno { 0 } else { n }])).size(11.0).color(c_tenue()));
                });
                let resp = col.interact(r.response.rect, egui::Id::unique(("modo", info.nombre)), egui::Sense::click());
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    self.modo_sel = m;
                }
            }
        });
        ui.add_space(14.0);

        // ---- Detalle del modo elegido ----
        let m = self.modo_sel;
        let info = info_modo(m);
        let lista: Vec<&'static Ajuste> = AJUSTES.iter().filter(|a| en_preset(a, m)).collect();
        let hechos = lista.iter().filter(|a| self.estados.get(a.id) == Some(&Estado::Activo)).count();
        tarjeta().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 0.0), Layout::right_to_left(Align::Center), |ui| {
                if m == Preset::Ninguno {
                    if ui.add_enabled(hay_cambios, egui::Button::new(RichText::new(format!("{}  {}", icono::DESHACER, t("Volver a Fábrica (L0)"))).color(Color32::WHITE)).fill(AMBAR.gamma_multiply(0.7)).corner_radius(9)).clicked() {
                        self.confirmar = Some(Confirmar::RevertirTodo);
                    }
                } else if boton_primario(ui, info.icono, &tf("Aplicar {}", &[&info.codigo])).clicked() {
                    self.confirmar = Some(Confirmar::Preset(m));
                }
                ui.add_space(12.0);
                ui.with_layout(Layout::left_to_right(Align::Min), |ui| {
                    insignia(ui, info.icono, info.color, 44.0);
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(negrita(t(info.nombre)).size(20.0).color(info.color));
                            ui.label(RichText::new(tf("perfil {}", &[&info.codigo])).monospace().size(12.0).color(c_tenue()));
                        });
                        ui.label(RichText::new(t(info.explicacion)).size(13.0).color(c_texto()));
                        ui.label(suave(tf("Para quién: {}", &[&t(info.para_quien)])).size(12.0));
                    });
                });
            });
            if m == Preset::Ninguno {
                ui.add_space(8.0);
                ui.label(suave(if hay_cambios {
                    "Revertir devuelve cada ajuste al valor exacto que tenía antes de cambiarlo (guardado en el registro de cambios)."
                } else {
                    "Tu equipo ya está como viene Windows: no hay ningún ajuste de NexosOptimatus aplicado."
                }).size(12.5));
                return;
            }
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.label(negrita(format!("{hechos}/{}", lista.len())).size(15.0));
                ui.label(suave(t("ajustes ya puestos")));
            });
            barra(ui, hechos as f32 / lista.len().max(1) as f32, info.color, 6.0);
        });
        if m == Preset::Ninguno {
            return;
        }
        ui.add_space(12.0);
        ui.columns(2, |cols| {
            // Qué cambia, por categoría
            tarjeta().show(&mut cols[0], |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(negrita(t("Qué cambia")).size(15.0));
                ui.label(suave(t("En color: lo que añade este modo respecto al anterior.")).size(11.5));
                for c in Categoria::MENU {
                    let de_cat: Vec<&&Ajuste> = lista.iter().filter(|a| a.cat == c).collect();
                    if de_cat.is_empty() {
                        continue;
                    }
                    ui.add_space(8.0);
                    let (ico, color) = estilo_categoria(c);
                    ui.label(RichText::new(format!("{ico}  {}", t(c.nombre()).to_uppercase())).size(10.5).color(color));
                    for a in de_cat {
                        let on = self.estados.get(a.id) == Some(&Estado::Activo);
                        let nuevo = a.preset == m;
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(if on { icono::CHECK_CIRCLE } else { "○" }).color(if on { VERDE } else { c_tenue() }));
                            ui.label(RichText::new(a.titulo).size(12.5).color(if nuevo { info.color } else if on { c_texto() } else { c_suave() }));
                        });
                    }
                }
            });
            // Efectos secundarios
            tarjeta().show(&mut cols[1], |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(negrita(t("Ten en cuenta")).size(15.0));
                ui.add_space(4.0);
                let avisos: Vec<(&str, &str)> = lista.iter().filter_map(|a| a.aviso.map(|v| (a.titulo, v))).collect();
                if avisos.is_empty() {
                    ui.label(suave(t("Sin efectos secundarios conocidos.")).size(12.5));
                }
                for (t, v) in avisos {
                    ui.add_space(4.0);
                    ui.label(RichText::new(t).size(12.5).color(c_texto()));
                    ui.label(RichText::new(format!("{}  {v}", icono::WARNING)).size(11.5).color(AMBAR));
                }
                ui.add_space(10.0);
                separador(ui);
                ui.add_space(6.0);
                ui.label(suave(t("Todo se puede deshacer: elige Fábrica (L0) o apaga cualquier ajuste suelto. Antes del primer cambio se crea el punto de restauración.")).size(11.5));
            });
        });
    }

    pub(crate) fn categoria(&mut self, ui: &mut egui::Ui, c: Categoria) {
        let (ico, color) = estilo_categoria(c);
        let lista_cat: Vec<&'static Ajuste> = AJUSTES.iter().filter(|a| a.cat == c).collect();
        let activos = if c == Categoria::Servicios {
            lista_cat.iter().filter(|a| self.servicio_desactivado(a)).count()
        } else {
            lista_cat.iter().filter(|a| self.estados.get(a.id) == Some(&Estado::Activo)).count()
        };
        ui.horizontal(|ui| {
            Frame::new().fill(c_tarjeta()).stroke(Stroke::new(1.0, c_borde())).corner_radius(9).inner_margin(egui::Margin::symmetric(10, 4)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(icono::BUSCAR).color(c_tenue()));
                    ui.add(egui::TextEdit::singleline(&mut self.filtro).hint_text(t("Buscar ajuste…")).frame(Frame::NONE).align(egui::Align2::LEFT_CENTER).desired_width(220.0));
                });
            });
            if c == Categoria::Interfaz && boton(ui, icono::REFRESCAR, t("Reiniciar Explorador")).clicked() {
                self.reiniciar_explorador();
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let plantilla = if c == Categoria::Servicios { "{} de {} desactivados" } else { "{} de {} activos" };
                ui.label(suave(tf(plantilla, &[&activos, &lista_cat.len()])));
                ui.label(RichText::new(ico).color(color));
            });
        });
        if c == Categoria::Servicios {
            ui.add_space(6.0);
            ui.label(suave("Solo servicios que no hacen falta en un PC de casa. Defender, Windows Update, Xbox y Office no aparecen.").size(12.5));
        }
        ui.add_space(10.0);
        // Pestañas de estado con contador
        let puesto = |app: &App, a: &Ajuste| if c == Categoria::Servicios { app.servicio_desactivado(a) } else { app.estados.get(a.id) == Some(&Estado::Activo) };
        let pendientes = lista_cat.iter().filter(|a| self.cola.get(a.id).is_some()).count();
        let nombres = [
            (t("Todos"), lista_cat.len()),
            (if c == Categoria::Servicios { t("Desactivados") } else { t("Activos") }, activos),
            (t("Sin aplicar"), lista_cat.len() - activos),
            (t("Pendientes"), pendientes),
        ];
        ui.horizontal(|ui| {
            for (i, (n, k)) in nombres.iter().enumerate() {
                if pildora(ui, n, Some(k.to_string()), self.filtro_estado == i).clicked() {
                    self.filtro_estado = i;
                }
            }
        });
        ui.add_space(10.0);
        let f = self.filtro.to_lowercase();
        let estado = self.filtro_estado;
        let lista: Vec<&'static Ajuste> = lista_cat
            .into_iter()
            .filter(|a| f.is_empty() || a.titulo.to_lowercase().contains(&f) || a.desc.to_lowercase().contains(&f))
            .filter(|a| match estado {
                1 => puesto(self, a),
                2 => !puesto(self, a),
                3 => self.cola.get(a.id).is_some(),
                _ => true,
            })
            .collect();
        if lista.is_empty() {
            ui.label(suave(t("Nada en esta pestaña.")));
        }
        ui.columns(2, |cols| {
            for (i, a) in lista.into_iter().enumerate() {
                if c == Categoria::Servicios {
                    self.tarjeta_servicio(&mut cols[i % 2], a);
                } else {
                    self.tarjeta_ajuste(&mut cols[i % 2], a, ico, color);
                }
                cols[i % 2].add_space(10.0);
            }
        });
    }

    pub(crate) fn tarjeta_ajuste(&mut self, ui: &mut egui::Ui, a: &'static Ajuste, ico: &str, color: Color32) {
        let est = self.estados.get(a.id).copied().unwrap_or(Estado::Cargando);
        let (on, pendiente) = self.interruptor_visible(a);
        let activo = on;
        let borde = if pendiente { AMBAR.gamma_multiply(0.7) } else if activo { c_acento().gamma_multiply(0.45) } else { c_borde() };
        let id_hover = egui::Id::unique(("tarjeta-hover", a.id));
        let encima = ui.ctx().data(|d| d.get_temp::<bool>(id_hover)).unwrap_or(false);
        let borde = if encima && !pendiente { c_acento().gamma_multiply(0.75) } else { borde };
        let fondo = if activo { c_resaltado() } else if encima { c_tarjeta_alta() } else { c_tarjeta() };
        let marco = tarjeta().fill(fondo).stroke(Stroke::new(1.0, borde));
        let mut pulsado_interruptor = false;
        let r = marco.show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 0.0), Layout::right_to_left(Align::Center), |ui| {
                match est {
                    Estado::Cargando | Estado::Trabajando => {
                        ui.add_sized(Vec2::new(44.0, 24.0), egui::Spinner::new());
                    }
                    _ => {
                        let r = interruptor(ui, on, est == Estado::Parcial && !pendiente);
                        let r = if pendiente {
                            r.on_hover_text("Pendiente: se aplica al pulsar «Aplicar cambios». Púlsalo otra vez para cancelarlo.")
                        } else if est == Estado::Parcial {
                            r.on_hover_text("Aplicado solo en parte. Púlsalo para revertir.")
                        } else {
                            r
                        };
                        if r.clicked() {
                            pulsado_interruptor = true;
                            self.cambiar_ajuste(a, !on);
                        }
                    }
                }
                ui.add_space(12.0);
                ui.with_layout(Layout::left_to_right(Align::Min), |ui| {
                    insignia(ui, ico, if activo { color } else { c_suave() }, 34.0);
                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        ui.label(negrita(a.titulo).size(14.0));
                        ui.label(suave(a.desc).size(12.5));
                        linea_tecnica(ui, a);
                        if let Some(av) = a.aviso {
                            ui.label(RichText::new(format!("{}  {av}", icono::WARNING)).size(12.0).color(AMBAR));
                        }
                        if pendiente {
                            let t = if on { "Pendiente: se activará al pulsar «Aplicar cambios»" } else { "Pendiente: se revertirá al pulsar «Aplicar cambios»" };
                            ui.label(RichText::new(format!("●  {t}")).size(11.5).color(AMBAR));
                        }
                    });
                });
            });
        });
        // Toda la tarjeta es pulsable: más cómodo que acertar en el interruptor.
        let resp = ui.interact(r.response.rect, egui::Id::unique(("tarjeta", a.id)), egui::Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        ui.ctx().data_mut(|d| d.insert_temp(id_hover, resp.hovered()));
        let listo = matches!(est, Estado::Activo | Estado::Inactivo | Estado::Parcial);
        if resp.clicked() && !pulsado_interruptor && listo {
            self.cambiar_ajuste(a, !on);
        }
    }

    pub(crate) fn tarjeta_servicio(&mut self, ui: &mut egui::Ui, a: &'static Ajuste) {
        let Some(Cambio::Servicio { nombre, def, .. }) = a.cambios.first().copied() else { return };
        let actual = self.servicios.get(&nombre.to_lowercase()).cloned();
        let trabajando = self.estados.get(a.id) == Some(&Estado::Trabajando);
        let pendiente = match self.cola.get(a.id) {
            Some(motor::Pendiente::Servicio(v)) => Some(v),
            _ => None,
        };
        let desactivado = match pendiente {
            Some(v) => v == Some("Disabled"),
            None => actual.as_deref().is_some_and(|v| v.eq_ignore_ascii_case("Disabled")),
        };
        let borde = if pendiente.is_some() { AMBAR.gamma_multiply(0.7) } else if desactivado { CIAN.gamma_multiply(0.4) } else { c_borde() };
        let marco = tarjeta().fill(if desactivado { c_resaltado() } else { c_tarjeta() }).stroke(Stroke::new(1.0, borde));
        marco.show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 0.0), Layout::right_to_left(Align::Center), |ui| {
                if trabajando {
                    ui.add_sized(Vec2::new(150.0, 26.0), egui::Spinner::new());
                } else {
                    match &actual {
                        None => {
                            ui.label(suave("No instalado").size(12.0));
                        }
                        Some(v) => {
                            let mut elegido: Option<Option<&'static str>> = None;
                            let texto = match pendiente {
                                Some(Some(p)) => format!("{} •", nombre_inicio(p)),
                                Some(None) => format!("Predeterminado ({}) •", nombre_inicio(def)),
                                None => nombre_inicio(v).to_string(),
                            };
                            egui::ComboBox::from_id_salt(a.id)
                                .selected_text(RichText::new(texto).color(if pendiente.is_some() { AMBAR } else { c_texto() }))
                                .width(150.0)
                                .show_ui(ui, |ui| {
                                    for op in ["Automatic", "Manual", "Disabled"] {
                                        if ui.selectable_label(v.eq_ignore_ascii_case(op), nombre_inicio(op)).clicked() {
                                            elegido = Some(Some(op));
                                        }
                                    }
                                    ui.separator();
                                    if ui.selectable_label(false, format!("Predeterminado ({})", nombre_inicio(def))).clicked() {
                                        elegido = Some(None);
                                    }
                                });
                            if let Some(e) = elegido {
                                self.cambiar_servicio(a, e);
                            }
                        }
                    }
                }
                ui.add_space(12.0);
                ui.with_layout(Layout::left_to_right(Align::Min), |ui| {
                    insignia(ui, icono::GEAR_SIX, if desactivado { CIAN } else { c_suave() }, 34.0);
                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        ui.label(negrita(a.titulo).size(14.0));
                        ui.label(suave(a.desc).size(12.5));
                        ui.label(RichText::new(nombre).size(11.0).monospace().color(c_tenue()));
                        if let Some(av) = a.aviso {
                            ui.label(RichText::new(format!("{}  {av}", icono::WARNING)).size(12.0).color(AMBAR));
                        }
                    });
                });
            });
        });
    }
}

/// Textos y estilo de cada modo.
pub(crate) struct InfoModo {
    pub nombre: &'static str,
    /// Nivel corto: L0…L4.
    pub codigo: &'static str,
    pub icono: &'static str,
    pub color: Color32,
    pub corto: &'static str,
    pub explicacion: &'static str,
    pub para_quien: &'static str,
    /// 0 (nada) a 4 (máximo impacto).
    pub nivel: usize,
}

pub(crate) fn info_modo(m: Preset) -> InfoModo {
    match m {
        Preset::Ninguno => InfoModo {
            nombre: "Fábrica",
            codigo: "L0",
            icono: icono::WINDOWS,
            color: c_suave(),
            corto: "Valores de fábrica de Windows",
            explicacion: "Deshace todo lo que haya cambiado NexosOptimatus y deja Windows como lo instaló Microsoft.",
            para_quien: "si algo va raro o quieres empezar de cero.",
            nivel: 0,
        },
        Preset::Seguro => InfoModo {
            nombre: "Blindaje de privacidad",
            codigo: "L1",
            icono: icono::SHIELD_CHECK,
            color: VERDE,
            corto: "Privacidad · sin riesgo",
            explicacion: "Menos telemetría, sin anuncios, sugerencias ni apps promocionadas. No toca el rendimiento, la red ni los juegos.",
            para_quien: "cualquier PC, también uno de trabajo o de la familia.",
            nivel: 1,
        },
        Preset::Equilibrado => InfoModo {
            nombre: "Ajuste equilibrado",
            codigo: "L2",
            icono: icono::SLIDERS,
            color: c_acento(),
            corto: "L1 + ajuste suave",
            explicacion: "Todo lo de L1 más plan de alto rendimiento, Modo juego, sin grabación en segundo plano y sin hibernación.",
            para_quien: "uso diario: estudiar, navegar, ver series y jugar de vez en cuando.",
            nivel: 2,
        },
        Preset::Rendimiento => InfoModo {
            nombre: "Baja latencia",
            codigo: "L3",
            icono: icono::LIGHTNING,
            color: AMBAR,
            corto: "L2 + menos latencia de sistema",
            explicacion: "Todo lo de L2 más menos animaciones y transparencias, núcleos de CPU siempre despiertos, sin freno de energía para las apps y PCIe sin ahorro.",
            para_quien: "PC de sobremesa siempre enchufado. Consume algo más de luz.",
            nivel: 3,
        },
        Preset::Gaming => InfoModo {
            nombre: "Competitivo",
            codigo: "L4",
            icono: icono::GAME_CONTROLLER,
            color: ROSA,
            corto: "L3 + latencia mínima en juegos",
            explicacion: "Todo lo de L3 más planificación de GPU por hardware, prioridad para juegos, ratón sin aceleración, USB sin suspensión, juegos en ventana optimizados y red sin límite multimedia.",
            para_quien: "partidas competitivas donde cada milisegundo cuenta.",
            nivel: 4,
        },
    }
}

/// Línea técnica de un ajuste: qué toca exactamente. La ruta completa sale al pasar el ratón.
pub(crate) fn linea_tecnica(ui: &mut egui::Ui, a: &Ajuste) {
    let Some(primero) = a.cambios.first() else { return };
    let extra = if a.cambios.len() > 1 { format!("  +{}", a.cambios.len() - 1) } else { String::new() };
    let rutas: Vec<String> = a.cambios.iter().map(|c| c.ruta()).collect();
    ui.label(RichText::new(format!("{}{extra}", primero.tecnico())).monospace().size(10.5).color(c_tenue()))
        .on_hover_text(format!("id: {}\n{}", a.id, rutas.join("\n")));
}
