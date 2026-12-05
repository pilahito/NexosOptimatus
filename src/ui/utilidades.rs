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
        self.tarjeta_diagnostico_rendimiento(ui);
        ui.add_space(14.0);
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

    fn tarjeta_diagnostico_rendimiento(&mut self, ui: &mut egui::Ui) {
        tarjeta().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(negrita("Diagnóstico de consumo y conexión").size(17.0));
                if self.midiendo_rendimiento {
                    ui.spinner();
                    ui.label(suave("Midiendo…"));
                } else if boton_primario(ui, icono::ESTETOSCOPIO, "Medir ahora").clicked() {
                    self.midiendo_rendimiento = true;
                    self.diagnostico_rendimiento = None;
                    self.tarea(|c| {
                        c.enviar(Msg::DiagnosticoRendimiento(Box::new(crate::diagnostico_rendimiento::recoger())));
                    });
                }
            });
            ui.label(suave("Solo lectura. Mide el consumo real y comprueba la puerta de enlace local; no descarga archivos ni aplica ajustes.").size(12.5));
            let Some(resultado) = self.diagnostico_rendimiento.as_ref() else { return };
            ui.add_space(8.0);
            let r = match resultado {
                Ok(r) => r,
                Err(e) => {
                    ui.colored_label(AMBAR, e);
                    return;
                }
            };
            const MIB: f64 = 1_048_576.0;
            ui.horizontal_wrapped(|ui| {
                if !r.cpu.is_empty() {
                    let media = r.cpu.iter().sum::<f64>() / r.cpu.len() as f64;
                    ui.label(format!("CPU media: {media:.1} %"));
                }
                if let Some((total, libre)) = r.ram_kib {
                    ui.label(format!("RAM: {:.1} / {:.1} GiB", (total - libre) / MIB, total / MIB));
                }
                if !r.disco.is_empty() {
                    let n = r.disco.len() as f64 * MIB;
                    let lectura = r.disco.iter().map(|m| m.0).sum::<f64>() / n;
                    let escritura = r.disco.iter().map(|m| m.1).sum::<f64>() / n;
                    ui.label(format!("Disco: {lectura:.1} MiB/s lectura · {escritura:.1} MiB/s escritura"));
                }
            });
            if !r.procesos.is_empty() {
                let mut por_ram: Vec<_> = r.procesos.iter().collect();
                por_ram.sort_by(|a, b| b.ram_bytes.total_cmp(&a.ram_bytes));
                ui.columns(2, |cols| {
                    cols[0].label(negrita("Más CPU (media)"));
                    for p in r.procesos.iter().take(6) {
                        cols[0].label(format!("{}: {:.1} %", p.nombre, p.cpu));
                    }
                    cols[1].label(negrita("Más RAM privada"));
                    for p in por_ram.into_iter().take(6) {
                        cols[1].label(format!("{}: {:.0} MiB", p.nombre, p.ram_bytes / MIB));
                    }
                });
            }
            ui.add_space(8.0);
            ui.label(negrita("Conexión de red"));
            if let Some(ruta) = &r.rutas {
                ui.label(format!("Ruta IPv4 preferida: {} ({}) · Enlace: {} · Puerta de enlace: {}",
                    ruta.interfaz, ruta.tipo, if ruta.enlace.is_empty() { "sin dato" } else { &ruta.enlace }, ruta.puerta));
            }
            if !r.ping.is_empty() {
                let recibidos: Vec<_> = r.ping.iter().flatten().copied().collect();
                let total = r.ping.len();
                let perdidos = total - recibidos.len();
                if recibidos.is_empty() {
                    ui.colored_label(AMBAR, format!("Puerta de enlace: sin respuesta ICMP ({perdidos}/{total}). No confirma por sí solo un corte."));
                } else {
                    let media = recibidos.iter().sum::<f64>() / recibidos.len() as f64;
                    let max = recibidos.iter().copied().fold(0.0, f64::max);
                    ui.label(format!("Puerta de enlace: {media:.1} ms media · {max:.0} ms máximo · {perdidos}/{total} sin respuesta"));
                }
            }
            for a in &r.adaptadores {
                if r.rutas.as_ref().is_some_and(|ruta| ruta.interfaz == a.interfaz)
                    || a.rx_mbps >= 0.1 || a.tx_mbps >= 0.1 || a.errores_rx > 0 || a.errores_tx > 0
                {
                    ui.label(format!("{}: ↓ {:.1} Mbps · ↑ {:.1} Mbps · Errores recibidos/enviados: {}/{}",
                        a.interfaz, a.rx_mbps, a.tx_mbps, a.errores_rx, a.errores_tx));
                }
            }
            if !r.adaptadores.is_empty() {
                ui.label(suave("El tráfico observado no es la velocidad máxima contratada.").size(12.0));
            }
            for aviso in &r.avisos { ui.colored_label(AMBAR, aviso); }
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
