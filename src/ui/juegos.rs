use crate::app::*;
use crate::catalogo::{self, Ajuste};
use crate::tema::{icono, *};
use crate::{juegos, perfiles};
use eframe::egui::{self, Align, Align2, Color32, CornerRadius, FontId, Frame, Layout, RichText, Sense, Stroke, Vec2};

/// Ajustes de sistema que el lanzador ofrece para jugar (columnas Gráficos y CPU y Red).
pub(crate) const AJUSTES_JUEGO: [&str; 8] = ["hags", "tdr", "grabacion-fondo", "pcie", "prioridad-juegos", "respuesta-sistema", "reparto-cpu", "network-throttling"];

impl App {
    pub(crate) fn seccion_juegos(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            Frame::new().fill(c_tarjeta()).stroke(Stroke::new(1.0, c_borde())).corner_radius(9).inner_margin(egui::Margin::symmetric(10, 4)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(icono::BUSCAR).color(c_tenue()));
                    ui.add(egui::TextEdit::singleline(&mut self.filtro_juegos).hint_text("Buscar juego…").frame(Frame::NONE).align(egui::Align2::LEFT_CENTER).desired_width(200.0));
                });
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if boton_primario(ui, icono::REFRESCAR, "Detectar juegos").clicked() {
                    self.cargar_juegos();
                }
                if let Some(l) = &self.juegos {
                    ui.label(suave(format!("{} juegos · cada uno con su perfil", l.len())));
                }
            });
        });
        ui.add_space(10.0);
        let Some(lista) = self.juegos.clone() else {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(suave("Buscando juegos y descargando carátulas…"));
            });
            return;
        };
        if lista.is_empty() {
            ui.label(suave("No se encontraron juegos de Steam, Epic Games ni Prism Launcher."));
            return;
        }
        let f = self.filtro_juegos.to_lowercase();
        let visibles: Vec<&juegos::Juego> = lista.iter().filter(|j| f.is_empty() || j.nombre.to_lowercase().contains(&f)).collect();
        if self.juego_sel.as_ref().is_none_or(|n| !lista.iter().any(|j| &j.nombre == n)) {
            self.juego_sel = visibles.first().map(|j| j.nombre.clone());
        }

        // ---- Carrusel de carátulas ----
        egui::ScrollArea::horizontal().id_salt("carrusel").auto_shrink([false, true]).show(ui, |ui| {
            ui.horizontal(|ui| {
                for j in &visibles {
                    let sel = self.juego_sel.as_deref() == Some(j.nombre.as_str());
                    if caratula(ui, j, sel, self.en_partida.contains(&j.nombre)).clicked() {
                        self.juego_sel = Some(j.nombre.clone());
                    }
                }
            });
        });
        ui.add_space(12.0);

        let Some(j) = lista.iter().find(|j| Some(&j.nombre) == self.juego_sel.as_ref()).cloned() else { return };
        let mut p = self.perfiles.get(&j.nombre).cloned().unwrap_or_default();
        if p.exe.is_none() {
            p.exe = j.exes.first().cloned();
        }
        let antes = p.clone();

        // ---- Cabecera del juego ----
        tarjeta().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                miniatura(ui, &j, Vec2::new(46.0, 62.0));
                ui.add_space(6.0);
                ui.vertical(|ui| {
                    ui.label(negrita(&j.nombre).size(18.0));
                    let ruta = p.exe.clone().or_else(|| j.carpeta.as_ref().map(|c| c.display().to_string())).unwrap_or_default();
                    let ruta = if ruta.chars().count() > 58 { format!("…{}", ruta.chars().rev().take(57).collect::<Vec<_>>().into_iter().rev().collect::<String>()) } else { ruta };
                    ui.label(RichText::new(ruta).size(11.0).monospace().color(c_tenue()));
                    ui.horizontal(|ui| {
                        pastilla(ui, j.etiqueta(), color_plataforma(&j));
                        if j.antitrampas {
                            pastilla(ui, &format!("{}  Antitrampas", icono::SHIELD_CHECK), AMBAR);
                        }
                        if self.en_partida.contains(&j.nombre) {
                            pastilla(ui, &format!("{}  En partida", icono::GAME_CONTROLLER), VERDE);
                        }
                        if j.carpeta.is_some() && ui.small_button("Abrir carpeta").clicked() {
                            juegos::abrir_carpeta(&j);
                        }
                    });
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let hechos = AJUSTES_JUEGO.iter().filter(|id| self.estados.get(*id) == Some(&Estado::Activo)).count();
                    columna_dato(ui, "AJUSTES DEL SISTEMA", &format!("{hechos} de {}", AJUSTES_JUEGO.len()), if hechos == AJUSTES_JUEGO.len() { VERDE } else { AMBAR });
                    let acciones = [p.plan_maximo, p.vaciar_dns, p.pausar_servicios, p.sin_freno, p.liberar_ram].iter().filter(|x| **x).count();
                    columna_dato(ui, "SOLO ESTA PARTIDA", &format!("{acciones} acciones"), VERDE);
                    columna_dato(ui, "PRIORIDAD", if j.antitrampas { "Normal" } else { p.prioridad.nombre() }, c_acento());
                });
            });
        });
        ui.add_space(10.0);

        // ---- FPS (PresentMon) ----
        let exe_nombre = p.exe.as_deref().and_then(|e| std::path::Path::new(e).file_name()).map(|n| n.to_string_lossy().to_string());
        self.tarjeta_fps(ui, &j.nombre, exe_nombre.as_deref());
        ui.add_space(10.0);

        // ---- Barra de ajustes que faltan ----
        let faltan: Vec<&'static Ajuste> = AJUSTES_JUEGO
            .iter()
            .filter_map(|id| catalogo::buscar(id))
            .filter(|a| self.estados.get(a.id) == Some(&Estado::Inactivo) && self.cola.get(a.id).is_none())
            .collect();
        ui.horizontal(|ui| {
            ui.label(RichText::new("PERFIL DE JUEGO").size(10.5).color(c_tenue()));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if faltan.is_empty() {
                    pastilla(ui, &format!("{}  Ajustes de sistema listos", icono::CHECK_CIRCLE), VERDE);
                } else if boton_primario(ui, icono::LIGHTNING, &format!("Aplicar a los {} que faltan", faltan.len()))
                    .on_hover_text("Pone de una vez los ajustes de sistema para juegos que aún no tienes. Crea antes el punto de restauración.")
                    .clicked()
                {
                    for a in &faltan {
                        self.cambiar_ajuste(a, true);
                    }
                    self.aplicar_cola();
                }
            });
        });
        ui.add_space(8.0);

        // ---- Cuatro columnas de ajustes ----
        let mut pulsado: Option<(&'static Ajuste, bool)> = None;
        ui.columns(4, |cols| {
            columna(&mut cols[0], "AL LANZAR", "se deshace al cerrar", c_acento(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(suave("Prioridad").size(12.5));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_enabled_ui(!j.antitrampas && p.exe.is_some(), |ui| {
                            egui::ComboBox::from_id_salt("prioridad").selected_text(p.prioridad.nombre()).width(118.0).show_ui(ui, |ui| {
                                for op in perfiles::Prioridad::TODAS {
                                    ui.selectable_value(&mut p.prioridad, op, op.nombre());
                                }
                            });
                        });
                    });
                });
                if j.antitrampas {
                    ui.label(RichText::new("Con antitrampas no se cambia la prioridad.").size(11.0).color(AMBAR));
                }
                fila_interruptor(ui, "Energía al máximo", &mut p.plan_maximo);
                fila_interruptor(ui, "Vaciar DNS", &mut p.vaciar_dns);
                ui.add_space(4.0);
                ui.label(suave("Ejecutable del juego").size(12.0));
                let actual = p.exe.as_deref().map(perfiles::nombre_exe).unwrap_or_else(|| "Sin elegir".into());
                egui::ComboBox::from_id_salt("exe").selected_text(actual).width(ui.available_width() - 8.0).show_ui(ui, |ui| {
                    for e in &j.exes {
                        let sel = p.exe.as_deref() == Some(e.as_str());
                        if ui.selectable_label(sel, perfiles::nombre_exe(e)).on_hover_text(e).clicked() {
                            p.exe = Some(e.clone());
                        }
                    }
                    if j.exes.is_empty() {
                        ui.label(suave("No se encontraron .exe"));
                    }
                });
            });
            columna(&mut cols[1], "MIENTRAS JUEGAS", "se deshace al cerrar", VIOLETA, |ui| {
                fila_interruptor(ui, "Pausar indexación", &mut p.pausar_servicios);
                fila_interruptor(ui, "Sin freno de Windows", &mut p.sin_freno);
                fila_interruptor(ui, "Liberar RAM si queda poca", &mut p.liberar_ram);
                ui.add_space(6.0);
                ui.label(RichText::new("Pausa Búsqueda de Windows y SysMain, evita que Windows limite la energía del juego y vacía la RAM en espera al lanzar y si baja del 15 %.").size(11.0).color(c_tenue()));
            });
            let mut fila_global = |ui: &mut egui::Ui, id: &str, texto: &str| {
                let Some(a) = catalogo::buscar(id) else { return };
                let est = self.estados.get(a.id).copied().unwrap_or(Estado::Cargando);
                ui.horizontal(|ui| {
                    ui.label(suave(texto).size(12.5)).on_hover_text(a.desc);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| match est {
                        Estado::Cargando | Estado::Trabajando => {
                            ui.spinner();
                        }
                        _ => {
                            let (on, pendiente) = self.interruptor_visible(a);
                            let r = interruptor(ui, on, est == Estado::Parcial || pendiente);
                            let r = if pendiente { r.on_hover_text("Pendiente: pulsa «Aplicar cambios» arriba") } else { r };
                            if r.clicked() {
                                pulsado = Some((a, !on));
                            }
                        }
                    });
                });
            };
            columna(&mut cols[2], "SISTEMA · GRÁFICOS", "quedan puestos", VERDE, |ui| {
                fila_global(ui, "hags", "Planificación de GPU");
                fila_global(ui, "tdr", "Recuperación de GPU");
                fila_global(ui, "grabacion-fondo", "Sin grabación de fondo");
                fila_global(ui, "pcie", "PCIe sin ahorro");
            });
            columna(&mut cols[3], "SISTEMA · CPU Y RED", "quedan puestos", CIAN, |ui| {
                fila_global(ui, "prioridad-juegos", "Prioridad de juegos");
                fila_global(ui, "respuesta-sistema", "Prioridad multimedia");
                fila_global(ui, "reparto-cpu", "Reparto de CPU");
                fila_global(ui, "network-throttling", "Sin límite de red");
            });
        });
        if let Some((a, activar)) = pulsado {
            self.cambiar_ajuste(a, activar);
        }
        ui.add_space(10.0);

        // ---- Argumentos y botón de jugar ----
        let mut jugar = false;
        ui.horizontal(|ui| {
            let ancho = ui.available_width() - 250.0;
            Frame::new().fill(c_tarjeta()).stroke(Stroke::new(1.0, c_borde())).corner_radius(10).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                ui.set_width(ancho);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("ARGUMENTOS").size(10.5).color(c_tenue()));
                    let habilitado = matches!(j.plataforma, juegos::Plataforma::Steam { .. });
                    ui.add_enabled(
                        habilitado,
                        egui::TextEdit::singleline(&mut p.argumentos)
                            .hint_text(if habilitado { "sin argumentos extra (p. ej. -dx12)" } else { "solo disponible en juegos de Steam" })
                            .frame(Frame::NONE)
                            .desired_width(ui.available_width()),
                    );
                });
            });
            let texto = format!("{}  Lanzar {}", icono::ROCKET_LAUNCH, recortar(&j.nombre, 18));
            let b = egui::Button::new(RichText::new(texto).size(15.0).color(Color32::WHITE)).fill(c_acento()).corner_radius(10).min_size(Vec2::new(236.0, 42.0));
            if ui.add_enabled(!self.en_partida.contains(&j.nombre), b).clicked() {
                jugar = true;
            }
        });

        if p != antes {
            let persistentes = p.exe != antes.exe || p.prioridad != antes.prioridad || p.sin_freno != antes.sin_freno;
            self.perfiles.insert(j.nombre.clone(), p.clone());
            if let Err(e) = perfiles::guardar(&self.perfiles) {
                self.canal.log(format!("ERROR al guardar el perfil: {e}"));
            }
            if persistentes {
                let (p2, ac) = (p.clone(), j.antitrampas);
                self.tarea(move |c| {
                    for l in perfiles::aplicar_persistentes(&p2, ac) {
                        c.log(l);
                    }
                });
            }
        }
        if jugar {
            self.en_partida.insert(j.nombre.clone());
            let (j2, p2) = (j.clone(), p.clone());
            self.tarea(move |c| {
                perfiles::jugar(&j2, &p2, &|m| c.log(m));
                c.enviar(Msg::PartidaFin(j2.nombre.clone()));
            });
        }
    }
}

pub(crate) fn recortar(t: &str, n: usize) -> String {
    if t.chars().count() > n { t.chars().take(n - 1).collect::<String>() + "…" } else { t.to_string() }
}

/// Carátula del juego o, si no hay, un degradado con sus iniciales.
pub(crate) fn miniatura(ui: &mut egui::Ui, j: &juegos::Juego, tam: Vec2) -> egui::Rect {
    match &j.portada {
        Some(ruta) => {
            // En Windows el cargador de egui espera file:///C:/… (tres barras); con dos lo trata como ruta de red.
            let barras = ruta.to_string_lossy().replace('\\', "/");
            let uri = if barras.starts_with('/') { format!("file://{barras}") } else { format!("file:///{barras}") };
            if matches!(j.plataforma, juegos::Plataforma::Steam { .. }) {
                ui.add(egui::Image::new(uri).fit_to_exact_size(tam).maintain_aspect_ratio(false).corner_radius(8)).rect
            } else {
                // Iconos nativos cuadrados, sin deformarlos para llenar una carátula vertical.
                let (r, _) = ui.allocate_exact_size(tam, Sense::hover());
                let zona = egui::Rect::from_center_size(r.center(), Vec2::splat(tam.x.min(tam.y)));
                egui::Image::new(uri).corner_radius(8).paint_at(ui, zona);
                r
            }
        }
        None => {
            let (r, _) = ui.allocate_exact_size(tam, Sense::hover());
            let c = color_plataforma(j);
            let p = ui.painter();
            p.rect_filled(r, CornerRadius::same(8), c.gamma_multiply(0.22));
            p.rect_filled(r.shrink2(Vec2::new(0.0, r.height() * 0.45)).translate(Vec2::new(0.0, r.height() * 0.45)), CornerRadius::same(8), c.gamma_multiply(0.12));
            let iniciales: String = j
                .nombre
                .split(|ch: char| !ch.is_alphanumeric())
                .filter(|w| !w.is_empty() && w.to_lowercase() != "minecraft")
                .take(2)
                .filter_map(|w| w.chars().next())
                .collect::<String>()
                .to_uppercase();
            p.text(r.center(), Align2::CENTER_CENTER, iniciales, fuente_negrita(tam.y * 0.26), c);
            r
        }
    }
}

pub(crate) fn caratula(ui: &mut egui::Ui, j: &juegos::Juego, sel: bool, jugando: bool) -> egui::Response {
    let tam = Vec2::new(138.0, 196.0);
    let r = miniatura(ui, j, tam);
    let resp = ui.interact(r, egui::Id::unique(("caratula", &j.nombre)), Sense::click());
    let p = ui.painter();
    // Degradado inferior para que el nombre se lea encima de la imagen.
    let pie = egui::Rect::from_min_max(egui::pos2(r.left(), r.bottom() - 52.0), r.max);
    let mut m = egui::Mesh::default();
    m.colored_vertex(pie.left_top(), Color32::from_black_alpha(0));
    m.colored_vertex(pie.right_top(), Color32::from_black_alpha(0));
    m.colored_vertex(pie.right_bottom(), Color32::from_black_alpha(220));
    m.colored_vertex(pie.left_bottom(), Color32::from_black_alpha(220));
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    p.add(egui::Shape::mesh(m));
    p.text(egui::pos2(r.left() + 9.0, r.bottom() - 22.0), Align2::LEFT_CENTER, recortar(&j.nombre, 17), fuente_negrita(12.5), Color32::WHITE);
    let sub = if jugando { "En partida" } else if sel { "Seleccionado" } else { j.etiqueta() };
    p.text(egui::pos2(r.left() + 9.0, r.bottom() - 9.0), Align2::LEFT_CENTER, sub, FontId::proportional(10.5), if sel || jugando { c_acento() } else { c_suave() });
    let borde = if sel { Stroke::new(2.0, c_acento()) } else if resp.hovered() { Stroke::new(1.0, c_suave()) } else { Stroke::new(1.0, c_borde()) };
    p.rect_stroke(r, CornerRadius::same(8), borde, egui::StrokeKind::Inside);
    resp
}

pub(crate) fn columna_dato(ui: &mut egui::Ui, titulo: &str, valor: &str, color: Color32) {
    ui.add_space(10.0);
    ui.allocate_ui_with_layout(Vec2::new(132.0, 40.0), Layout::top_down(Align::Min), |ui| {
        ui.set_width(132.0);
        ui.label(RichText::new(titulo).size(10.0).color(c_tenue()));
        ui.label(negrita(valor).size(14.0).color(color));
    });
}

pub(crate) fn columna(ui: &mut egui::Ui, titulo: &str, sub: &str, color: Color32, contenido: impl FnOnce(&mut egui::Ui)) {
    tarjeta().show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.set_min_height(170.0);
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
            ui.painter().rect_filled(r, CornerRadius::same(5), color.gamma_multiply(0.3));
            ui.painter().rect_filled(r.shrink(5.0), CornerRadius::same(2), color);
            ui.vertical(|ui| {
                ui.label(negrita(titulo).size(12.0));
                ui.label(RichText::new(sub).size(10.5).color(c_tenue()));
            });
        });
        ui.add_space(8.0);
        contenido(ui);
    });
}

pub(crate) fn fila_interruptor(ui: &mut egui::Ui, texto: &str, valor: &mut bool) {
    ui.horizontal(|ui| {
        ui.label(suave(texto).size(12.5));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if interruptor(ui, *valor, false).clicked() {
                *valor = !*valor;
            }
        });
    });
}

pub(crate) fn color_plataforma(j: &juegos::Juego) -> Color32 {
    match j.plataforma {
        juegos::Plataforma::Steam { .. } => c_acento(),
        juegos::Plataforma::Epic { .. } => Color32::from_rgb(200, 200, 210),
        juegos::Plataforma::Prism { .. } => VERDE,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn ajustes_del_lanzador_existen() {
        for id in super::AJUSTES_JUEGO {
            let a = crate::catalogo::buscar(id).unwrap_or_else(|| panic!("{id} no está en el catálogo"));
            assert!(matches!(a.cat, crate::catalogo::Categoria::Gaming | crate::catalogo::Categoria::Rendimiento | crate::catalogo::Categoria::Red), "{id} en categoría rara");
        }
    }
}
