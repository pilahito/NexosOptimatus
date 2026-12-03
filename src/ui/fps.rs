//! Tarjeta «FPS» de cada juego: medición en vivo, prueba de duración fija con media y 1 % bajo,
//! historial para comparar antes y después de optimizar, y contador encima del juego.

use super::juegos::columna_dato;
use crate::app::*;
use crate::fps::{self, Medicion, Prueba};
use crate::tema::{icono, *};
use eframe::egui::{self, Align, Color32, CornerRadius, Layout, Pos2, RichText, Sense, Stroke, Vec2};
use std::sync::mpsc::channel;

/// Duraciones de prueba ofrecidas (segundos).
const DURACIONES: [u32; 3] = [30, 60, 120];

impl App {
    /// Recoge lo que llega de PresentMon y guarda la prueba al terminar.
    pub(crate) fn procesar_fps(&mut self) {
        let (Some(rx), Some(m)) = (&self.fps_rx, &mut self.fps) else { return };
        let mut fin = false;
        while let Ok(ev) = rx.try_recv() {
            fin |= matches!(ev, fps::Evento::Fin(_));
            m.recibir(ev);
        }
        if !fin {
            return;
        }
        self.fps_rx = None;
        match &m.terminada {
            Some(Err(e)) => self.canal.log(format!("FPS: {e}")),
            Some(Ok(())) if m.prueba.is_some() && !m.tiempos.is_empty() => {
                let r = fps::resumir(&m.tiempos);
                let p = Prueba { fecha: crate::sistema::fecha_hora(self.desfase), juego: m.juego.clone(), resumen: r };
                fps::guardar_prueba(&p);
                self.canal.log(format!("Prueba de FPS de {}: media {:.0}, 1 % bajo {:.0}, 0,1 % bajo {:.0}", m.juego, r.media, r.bajo_1, r.bajo_01));
                self.fps_pruebas = None; // se vuelve a leer
            }
            Some(Ok(())) if m.tiempos.is_empty() => self.canal.log(format!("FPS: no llegó ningún fotograma de {}.", m.exe)),
            _ => {}
        }
    }

    fn iniciar_fps(&mut self, juego: &str, exe: &str, prueba: Option<u32>) {
        if let Some(m) = self.fps.take() {
            m.detener();
        }
        let (tx, rx) = channel();
        let ctx = self.canal.ctx_clon();
        match Medicion::iniciar(juego, exe, prueba, move |ev| {
            let _ = tx.send(ev);
            ctx.request_repaint();
        }) {
            Ok(m) => {
                self.canal.log(match prueba {
                    Some(s) => format!("Prueba de FPS de {s} s en {exe} (PresentMon {}).", fps::VERSION_PRESENTMON),
                    None => format!("Midiendo FPS de {exe} (PresentMon {}).", fps::VERSION_PRESENTMON),
                });
                self.fps = Some(m);
                self.fps_rx = Some(rx);
            }
            Err(e) => self.canal.log(format!("FPS: {e}")),
        }
    }

    fn detener_fps(&mut self) {
        if let Some(m) = &mut self.fps {
            m.detener();
            if m.terminada.is_none() {
                m.terminada = Some(Ok(()));
            }
        }
        self.fps_rx = None;
    }

    /// Texto corto para el contador flotante, si hay medición.
    pub(crate) fn texto_fps(&self) -> Option<String> {
        let m = self.fps.as_ref()?;
        if m.terminada.is_some() {
            return None;
        }
        Some(match fps::fps_actual(&m.tiempos) {
            Some(f) => {
                let r = fps::resumir(&m.tiempos[m.tiempos.len().saturating_sub(20_000)..]);
                format!("FPS {f:.0}   1% {:.0}", r.bajo_1)
            }
            None => "FPS —".to_string(),
        })
    }

    pub(crate) fn tarjeta_fps(&mut self, ui: &mut egui::Ui, juego: &str, exe: Option<&str>) {
        if self.fps_pruebas.as_ref().is_none_or(|(j, _)| j != juego) {
            self.fps_pruebas = Some((juego.to_string(), fps::pruebas_de(juego)));
        }
        let mut accion: Option<Option<u32>> = None;
        let mut detener = false;
        let mut limpiar = false;
        tarjeta().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                insignia(ui, icono::GAUGE, CIAN, 30.0);
                ui.vertical(|ui| {
                    ui.label(negrita("Rendimiento del juego").size(15.0));
                    ui.label(suave(format!("PresentMon {} (Intel, MIT): lee los eventos de Windows, no toca el juego. Válido con antitrampas.", fps::VERSION_PRESENTMON)).size(11.5));
                });
            });
            ui.add_space(8.0);

            let Some(exe) = exe else {
                ui.label(suave("Elige el ejecutable del juego en su perfil para poder medir.").size(12.5));
                return;
            };
            let medicion_aqui = self.fps.as_ref().filter(|m| m.juego == juego);
            let otra = self.fps.as_ref().filter(|m| m.juego != juego && m.terminada.is_none()).map(|m| m.juego.clone());

            match medicion_aqui {
                Some(m) => {
                    let en_curso = m.terminada.is_none();
                    let muestras = if en_curso {
                        &m.tiempos[m.tiempos.len().saturating_sub(20_000)..]
                    } else {
                        &m.tiempos[..]
                    };
                    let r = fps::resumir(muestras);
                    let ahora = fps::fps_actual(&m.tiempos);
                    if m.tiempos.is_empty() && en_curso {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(suave(format!("Esperando fotogramas de {exe}… Abre el juego si no lo está.")).size(12.5));
                        });
                    } else {
                        ui.horizontal_wrapped(|ui| {
                            let principal = if en_curso { ahora.map(|f| format!("{f:.0}")).unwrap_or("—".into()) } else { format!("{:.0}", r.media) };
                            ui.vertical(|ui| {
                                ui.label(RichText::new(if en_curso { "AHORA" } else { "MEDIA" }).size(10.0).color(c_tenue()));
                                ui.label(negrita(principal).size(34.0).color(CIAN));
                            });
                            if en_curso {
                                columna_dato(ui, "MEDIA", &format!("{:.0} FPS", r.media), c_texto());
                            }
                            columna_dato(ui, "1 % BAJO", &format!("{:.0} FPS", r.bajo_1), color_bajo(r.bajo_1, r.media));
                            columna_dato(ui, "0,1 % BAJO", &format!("{:.0} FPS", r.bajo_01), color_bajo(r.bajo_01, r.media));
                        });
                        grafica_fps(ui, &m.historia);
                        if !en_curso {
                            if let Some(d) = r.detalle {
                                ui.add_space(6.0);
                                detalle_benchmark(ui, d, r.fotogramas);
                            }
                        }
                    }
                    if let (Some(s), true) = (m.prueba, en_curso) {
                        let frac = (m.inicio.elapsed().as_secs_f32() / s as f32).min(1.0);
                        ui.add_space(4.0);
                        barra(ui, frac, c_acento(), 6.0);
                        ui.label(suave(format!("Prueba de {s} s: {:.0} s", m.inicio.elapsed().as_secs_f32().min(s as f32))).size(11.5));
                        ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
                    }
                    if let Some(Err(e)) = &m.terminada {
                        ui.label(RichText::new(e).size(12.5).color(ROJO));
                    }
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if en_curso {
                            if boton(ui, icono::CERRAR, "Detener").clicked() {
                                detener = true;
                            }
                        } else if boton(ui, icono::REFRESCAR, "Nueva medición").clicked() {
                            limpiar = true;
                        }
                        ui.add_space(8.0);
                        if interruptor(ui, self.mini_monitor, false).on_hover_text("Ventana pequeña siempre encima. Se ve sobre juegos en «pantalla completa sin bordes» o en ventana.").clicked() {
                            self.mini_monitor = !self.mini_monitor;
                        }
                        ui.label(suave("Contador encima del juego").size(12.5));
                    });
                }
                None => {
                    if let Some(o) = &otra {
                        ui.label(suave(format!("Ya se está midiendo {o}. Detén esa medición para medir este juego.")).size(12.5));
                    }
                    ui.horizontal(|ui| {
                        ui.add_enabled_ui(otra.is_none(), |ui| {
                            if boton(ui, icono::GAUGE, "Medir en vivo").on_hover_text("Muestra los FPS mientras juegas, sin límite de tiempo.").clicked() {
                                accion = Some(None);
                            }
                            for s in DURACIONES {
                                let b = if s == 60 { boton_primario(ui, icono::LIGHTNING, &format!("Prueba de {s} s")) } else { boton(ui, "", &format!("{s} s")) };
                                if b.on_hover_text("Mide FPS, tirones y cuánto tiempo mantienes 60 o 120 FPS. Guarda el resultado para comparar.").clicked() {
                                    accion = Some(Some(s));
                                }
                            }
                        });
                    });
                    ui.label(suave("Consejo: juega la misma zona o repetición en cada prueba para que la comparación sea justa.").size(11.5));
                }
            }

            // ---- Historial ----
            let pruebas = self.fps_pruebas.as_ref().map(|(_, v)| v.clone()).unwrap_or_default();
            if !pruebas.is_empty() {
                ui.add_space(8.0);
                separador(ui);
                ui.label(RichText::new("PRUEBAS GUARDADAS").size(10.5).color(c_tenue()));
                ui.label(suave("Compara la misma escena, duración y ajustes gráficos.").size(11.5));
                for (i, p) in pruebas.iter().take(5).enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&p.fecha).size(12.0).monospace().color(c_suave()));
                        ui.label(RichText::new(format!("{:.0} s", p.resumen.segundos)).size(12.0).color(c_tenue()));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new(format!("0,1 %: {:.0}", p.resumen.bajo_01)).size(12.0).color(c_suave()));
                            ui.label(RichText::new(format!("1 %: {:.0}", p.resumen.bajo_1)).size(12.0).color(c_suave()));
                            if let Some(ant) = pruebas.get(i + 1) {
                                let d = (p.resumen.media - ant.resumen.media) / ant.resumen.media.max(1.0) * 100.0;
                                let (c, s) = if d >= 0.5 { (VERDE, "+") } else if d <= -0.5 { (ROJO, "") } else { (c_tenue(), "±") };
                                ui.label(RichText::new(format!("{s}{d:.0} %")).size(12.0).color(c));
                            }
                            ui.label(negrita(format!("{:.0} FPS", p.resumen.media)).size(13.0));
                        });
                    });
                    if let Some(d) = p.resumen.detalle {
                        if i == 0 {
                            detalle_benchmark(ui, d, p.resumen.fotogramas);
                        } else {
                            ui.collapsing(format!("Detalles · {}", p.fecha), |ui| {
                                detalle_benchmark(ui, d, p.resumen.fotogramas);
                            });
                        }
                    }
                }
            }
        });
        if detener {
            self.detener_fps();
        }
        if limpiar {
            self.fps = None;
        }
        if let Some(prueba) = accion {
            self.iniciar_fps(juego, exe.unwrap_or_default(), prueba);
        }
    }
}

fn detalle_benchmark(ui: &mut egui::Ui, d: fps::Detalle, fotogramas: usize) {
    ui.horizontal_wrapped(|ui| {
        columna_dato(ui, "MÍN. / MÁX.", &format!("{:.0} / {:.0} FPS", d.min_fps, d.max_fps), c_texto());
        columna_dato(ui, "TIEMPO A ≥60 FPS", &format!("{:.1} %", d.tiempo_60), CIAN);
        columna_dato(ui, "TIEMPO A ≥120 FPS", &format!("{:.1} %", d.tiempo_120), CIAN);
        columna_dato(ui, "FOTOGRAMAS", &format!("{fotogramas}"), c_texto());
    }).response.on_hover_text("Los límites mínimo y máximo son instantáneos. Los porcentajes se calculan sobre el tiempo observado, no sobre el número de fotogramas.");
}

fn color_bajo(bajo: f32, media: f32) -> Color32 {
    if media <= 0.0 {
        c_texto()
    } else if bajo >= media * 0.7 {
        VERDE
    } else if bajo >= media * 0.45 {
        AMBAR
    } else {
        ROJO
    }
}

fn grafica_fps(ui: &mut egui::Ui, historia: &[f32]) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 70.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same(8), c_tarjeta_alta());
    p.rect_stroke(r, CornerRadius::same(8), Stroke::new(1.0, c_borde()), egui::StrokeKind::Inside);
    if historia.len() < 2 {
        return;
    }
    let datos = &historia[historia.len().saturating_sub(120)..];
    let techo = datos.iter().cloned().fold(30.0_f32, f32::max) * 1.15;
    let dentro = r.shrink2(Vec2::new(8.0, 8.0));
    let paso = dentro.width() / (datos.len() - 1) as f32;
    let puntos: Vec<Pos2> = datos.iter().enumerate().map(|(i, v)| Pos2::new(dentro.left() + paso * i as f32, dentro.bottom() - v / techo * dentro.height())).collect();
    serie(p, &puntos, dentro.bottom(), CIAN);
    p.text(dentro.left_top(), egui::Align2::LEFT_TOP, format!("{techo:.0}"), egui::FontId::proportional(10.0), c_tenue());
}
