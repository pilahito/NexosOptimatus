use crate::app::*;
use crate::i18n::{self, t, tf};
use crate::sistema_app::{self, Actualizacion};
use crate::tema::{self, icono, *};
use eframe::egui::{self, Align, Color32, CornerRadius, Layout, RichText, Sense, Stroke, Vec2};

impl App {
    /// Aplica la configuración guardada y recarga las fuentes al cambiar de variante CJK.
    pub(crate) fn aplicar_config(&mut self, ctx: &egui::Context) {
        let idioma_anterior = i18n::actual();
        i18n::elegir(self.config.idioma);
        tema::elegir_tema(self.config.tema);
        tema::elegir_acento(self.config.acento);
        tema::elegir_personalizado(self.config.acento_personalizado);
        let idioma_actual = i18n::actual();
        let cjk = i18n::necesita_cjk(idioma_actual);
        if cjk || i18n::necesita_cjk(idioma_anterior) {
            tema::instalar(ctx, cjk);
        } else {
            tema::aplicar_visuales(ctx);
        }
        self.crear_punto = self.config.punto_restauracion;
    }

    fn guardar_config(&mut self, ctx: &egui::Context) {
        crate::config::guardar(&self.config);
        self.aplicar_config(ctx);
    }

    pub(crate) fn buscar_actualizacion(&mut self) {
        if self.comprobando_version {
            return;
        }
        self.comprobando_version = true;
        self.tarea(|c| c.enviar(Msg::Actualizacion(sistema_app::comprobar())));
    }

    fn cambiar_autoarranque(&mut self, activar: bool) {
        self.autoarranque = None;
        let minimizado = self.arranque_minimizado;
        self.tarea(move |c| {
            let r = if activar { sistema_app::activar_arranque(minimizado) } else { sistema_app::desactivar_arranque() };
            match r {
                Ok(()) => c.log(if activar { "NexosOptimatus se abrirá al iniciar sesión." } else { "NexosOptimatus ya no se abre al iniciar Windows." }),
                Err(e) => c.log(format!("ERROR con el arranque automático: {e}")),
            }
            c.enviar(Msg::Autoarranque(sistema_app::arranque_activo()));
        });
    }

    pub(crate) fn configuracion(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let mut cambiado = false;

        ui.columns(2, |cols| {
            // ---------- Columna izquierda: aspecto ----------
            let ui = &mut cols[0];
            seccion(ui, icono::GLOBE, c_acento(), t("Idioma"), |ui| {
                ui.label(suave(t("Idioma de la interfaz. Los textos de cada ajuste se traducirán en próximas versiones.")).size(12.0));
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    for (i, (codigo, nombre)) in i18n::IDIOMAS.iter().enumerate() {
                        // La fuente CJK solo se carga si ese idioma está activo.
                        let etiqueta = match *codigo {
                            "zh" if i18n::actual() != i => t("Chino simplificado"),
                            "ja" if i18n::actual() != i => t("Japonés"),
                            _ => *nombre,
                        };
                        if pildora(ui, etiqueta, None, self.config.idioma == i).clicked() && self.config.idioma != i {
                            self.config.idioma = i;
                            cambiado = true;
                        }
                    }
                });
            });
            ui.add_space(10.0);
            seccion(ui, icono::SPARKLE, ROSA, t("Color de acento"), |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (i, (nombre, color)) in tema::ACENTOS.iter().enumerate() {
                        let sel = self.config.acento_personalizado.is_none() && self.config.acento == i;
                        let (r, resp) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::click());
                        let pt = ui.painter();
                        pt.circle_filled(r.center(), 13.0, *color);
                        if sel {
                            pt.circle_stroke(r.center(), 16.0, Stroke::new(2.0, c_texto()));
                        }
                        if resp.on_hover_text(t(nombre)).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && !sel {
                            self.config.acento = i;
                            self.config.acento_personalizado = None;
                            cambiado = true;
                        }
                    }
                });
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    let preset = tema::ACENTOS[self.config.acento.min(tema::ACENTOS.len() - 1)].1;
                    let mut rgb = self.config.acento_personalizado.unwrap_or([preset.r(), preset.g(), preset.b()]);
                    ui.label(t("Color personalizado"));
                    if ui.color_edit_button_srgb(&mut rgb).changed() {
                        self.config.acento_personalizado = Some(rgb);
                        cambiado = true;
                    }
                    if self.config.acento_personalizado.is_some()
                        && ui.small_button(t("Usar color predefinido")).clicked() {
                        self.config.acento_personalizado = None;
                        cambiado = true;
                    }
                });
            });

            let ui = &mut cols[1];
            seccion(ui, icono::LAYOUT, VIOLETA, t("Tema"), |ui| {
                let seguir = self.config.tema == tema::TEMA_WINDOWS;
                ui.horizontal_wrapped(|ui| {
                    for (indice, nombre) in [(0, "Oscuro"), (tema::TEMA_CLARO, "Claro"), (tema::TEMA_WINDOWS, "Seguir Windows")] {
                        let seleccionado = self.config.tema == indice;
                        if pildora(ui, t(nombre), None, seleccionado).clicked() && !seleccionado {
                            self.config.tema = indice;
                            cambiado = true;
                        }
                    }
                });
                if seguir {
                    ui.label(suave(t(if tema::es_claro() { "Windows: claro" } else { "Windows: oscuro" })).size(12.0));
                }
                ui.add_space(4.0);
                ui.columns(2, |c2| {
                    for (i, p) in tema::TEMAS.iter().enumerate() {
                        let col = &mut c2[i % 2];
                        let sel = self.config.tema == i;
                        let (r, resp) = col.allocate_exact_size(Vec2::new(col.available_width(), 58.0), Sense::click());
                        let pt = col.painter();
                        pt.rect_filled(r, CornerRadius::same(10), p.fondo);
                        pt.rect_stroke(r, CornerRadius::same(10), Stroke::new(if sel { 2.0 } else { 1.0 }, if sel { c_acento() } else { p.borde }), egui::StrokeKind::Inside);
                        // muestra: barra lateral + tarjeta
                        let lateral = egui::Rect::from_min_size(r.min + Vec2::new(6.0, 6.0), Vec2::new(18.0, r.height() - 12.0));
                        pt.rect_filled(lateral, CornerRadius::same(4), p.lateral);
                        let tarjeta = egui::Rect::from_min_size(r.min + Vec2::new(30.0, 10.0), Vec2::new(38.0, 22.0));
                        pt.rect_filled(tarjeta, CornerRadius::same(4), p.tarjeta);
                        pt.rect_filled(egui::Rect::from_min_size(tarjeta.min + Vec2::new(4.0, 14.0), Vec2::new(20.0, 3.0)), CornerRadius::same(1), c_acento());
                        pt.text(r.left_bottom() + Vec2::new(30.0, -10.0), egui::Align2::LEFT_BOTTOM, t(p.nombre), egui::FontId::proportional(12.5), p.texto);
                        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && !sel {
                            self.config.tema = i;
                            cambiado = true;
                        }
                        col.add_space(6.0);
                    }
                });
            });
        });
        ui.add_space(10.0);
        ui.columns(2, |cols| {
            let ui = &mut cols[0];
            seccion(ui, icono::POWER, VERDE, t("Iniciar con Windows"), |ui| {
                ui.label(suave(t("Se abre al iniciar sesión, ya como administrador y sin aviso de UAC (tarea programada).")).size(12.0));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    match self.autoarranque {
                        None => {
                            ui.spinner();
                        }
                        Some(on) => {
                            if interruptor(ui, on, false).clicked() {
                                self.cambiar_autoarranque(!on);
                            }
                            ui.label(RichText::new(if on { t("Activado") } else { t("Desactivado") }).color(if on { VERDE } else { c_suave() }));
                        }
                    }
                    ui.add_space(12.0);
                    ui.checkbox(&mut self.arranque_minimizado, t("Abrir minimizada"));
                });
            });
            ui.add_space(10.0);
            seccion(ui, icono::SHIELD_CHECK, AMBAR, t("Seguridad"), |ui| {
                if ui.checkbox(&mut self.config.punto_restauracion, t("Punto de restauración antes del primer cambio")).changed() {
                    cambiado = true;
                }
            });

            let ui = &mut cols[1];
            seccion(ui, icono::ACTUALIZAR, c_acento(), t("Actualizaciones"), |ui| {
                ui.label(suave(tf("Versión instalada: {}", &[&env!("CARGO_PKG_VERSION")])).size(12.0));
                ui.add_space(4.0);
                if ui.checkbox(&mut self.config.buscar_actualizaciones, t("Buscar actualizaciones al abrir la app")).changed() {
                    cambiado = true;
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.add_enabled(!self.comprobando_version, egui::Button::new(format!("{}  {}", icono::REFRESCAR, t("Buscar ahora"))).corner_radius(9)).clicked() {
                        self.buscar_actualizacion();
                    }
                    if self.comprobando_version {
                        ui.spinner();
                    }
                });
                ui.add_space(4.0);
                match &self.actualizacion {
                    None => {}
                    Some(Actualizacion::AlDia(v)) => {
                        ui.label(RichText::new(format!("{}  {}", icono::CHECK_CIRCLE, tf("Estás al día ({}).", &[v]))).color(VERDE));
                    }
                    Some(Actualizacion::Nueva { version, url }) => {
                        let url = url.clone();
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(tf("Hay una versión nueva: {}", &[version])).color(AMBAR));
                            if boton_primario(ui, icono::DESCARGA, t("Descargar")).clicked() {
                                sistema_app::abrir_web(&url);
                            }
                        });
                    }
                    Some(Actualizacion::SinPublicar) => {
                        ui.label(suave(t("Aún no hay versiones publicadas en GitHub.")).size(12.0));
                    }
                    Some(Actualizacion::RepositorioNoDisponible) => {
                        ui.label(suave(t("El repositorio de GitHub no está disponible para esta compilación.")).size(12.0));
                    }
                    Some(Actualizacion::Error(e)) => {
                        ui.label(RichText::new(tf("No se pudo comprobar: {}", &[e])).size(12.0).color(ROJO));
                    }
                }
            });
            ui.add_space(10.0);
            seccion(ui, icono::CORAZON, ROSA, t("Apoya el proyecto"), |ui| {
                ui.label(suave(t("NexosOptimatus es gratis y de código abierto, sin muros de pago. Si te ayuda, puedes invitar a un café al autor.")).size(12.0));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let b = egui::Button::new(RichText::new(format!("{}  {}", icono::CORAZON, t("Donar en Ko-fi"))).color(Color32::WHITE))
                        .fill(Color32::from_rgb(255, 94, 91))
                        .corner_radius(9);
                    if ui.add(b).on_hover_text(sistema_app::KOFI).clicked() {
                        sistema_app::abrir_web(sistema_app::KOFI);
                    }
                    let repo = format!("https://github.com/{}", sistema_app::REPO);
                    if boton(ui, icono::GITHUB, t("Código fuente")).on_hover_text(&repo).clicked() {
                        sistema_app::abrir_web(&repo);
                    }
                });
            });
        });

        ui.add_space(10.0);
        ui.columns(2, |cols| {
            seccion(&mut cols[0], icono::APP_WINDOW, c_acento(), t("Monitor flotante"), |ui| {
                ui.label(suave(t("CPU, memoria y temperatura de GPU si está disponible.")).size(12.0));
                if ui.checkbox(&mut self.mini_monitor, t("Mostrar monitor flotante")).changed() {
                    ctx.request_repaint();
                }
                ui.horizontal_wrapped(|ui| {
                    ui.label(t("Tamaño"));
                    for (i, nombre) in ["Compacto", "Normal", "Grande"].into_iter().enumerate() {
                        if pildora(ui, t(nombre), None, self.config.monitor.tamano == i).clicked()
                            && self.config.monitor.tamano != i {
                            self.config.monitor.tamano = i;
                            cambiado = true;
                        }
                    }
                });
                cambiado |= ui.add(egui::Slider::new(&mut self.config.monitor.opacidad, 55..=100)
                    .suffix("%").text(t("Opacidad del fondo"))).changed();
                cambiado |= ui.checkbox(&mut self.config.monitor.encima, t("Mantener encima")).changed();
                cambiado |= ui.checkbox(&mut self.config.monitor.mostrar_fps, t("Mostrar FPS durante una medición")).changed();
                ui.label(suave(t("Inicia la medición en Juegos. El monitor es una ventana independiente, no se inyecta en el juego. Úsalo en ventana o pantalla completa sin bordes.")).size(11.5));
            });
            seccion(&mut cols[1], icono::LAYOUT, CIAN, t("Capturas de Windows"), |ui| {
                ui.label(suave(t("Pulsa Win + Mayús + S para seleccionar una zona. Abre la notificación de Windows para recortar, anotar o guardar la captura.")).size(12.0));
                ui.add_space(4.0);
                ui.label(RichText::new("Win + Shift + S").monospace().color(c_texto()));
                ui.label(suave(t("NexosOptimatus no captura ni guarda la pantalla por su cuenta.")).size(11.5));
            });
        });

        if cambiado {
            self.guardar_config(&ctx);
        }
    }
}

/// Tarjeta con icono y título para cada bloque de Configuración.
fn seccion(ui: &mut egui::Ui, ico: &str, color: Color32, titulo: &str, contenido: impl FnOnce(&mut egui::Ui)) {
    tarjeta().show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.with_layout(Layout::top_down(Align::Min), |ui| {
            ui.horizontal(|ui| {
                insignia(ui, ico, color, 30.0);
                ui.label(negrita(titulo).size(15.0));
            });
            ui.add_space(6.0);
            contenido(ui);
        });
    });
}
