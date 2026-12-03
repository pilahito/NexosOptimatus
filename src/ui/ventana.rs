//! Ventana sin marco del tema NexWin: barra de título propia (arrastrar, doble clic para maximizar,
//! minimizar, maximizar y cerrar) y bordes para cambiar el tamaño. Mismo estilo que `nexui::title_bar`.

use crate::app::App;
use crate::tema::{self, icono, *};
use eframe::egui::{self, Align, Align2, Color32, CursorIcon, FontId, Layout, Mesh, Pos2, Rect, RichText, Sense, Shape, Stroke, Vec2, ViewportCommand};
use eframe::egui::viewport::ResizeDirection;

/// Alto de la barra de título.
pub(crate) const ALTO_BARRA: f32 = 40.0;

#[derive(Clone, Copy, PartialEq)]
enum BotonVentana {
    Minimizar,
    Maximizar,
    Restaurar,
    Cerrar,
}

impl App {
    /// Quita o pone el marco de Windows cuando se cambia de tema.
    pub(crate) fn sincronizar_marco(&mut self, ctx: &egui::Context) {
        let sin_marco = tema::es_nexwin();
        if sin_marco != self.sin_marco {
            self.sin_marco = sin_marco;
            ctx.send_viewport_cmd(ViewportCommand::Decorations(!sin_marco));
        }
    }

    pub(crate) fn barra_titulo(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let rect = ui.max_rect();
        let arrastre = ui.interact(rect, ui.make_persistent_id("barra_titulo"), Sense::click_and_drag());
        let maximizada = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        if arrastre.double_clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximizada));
        } else if arrastre.drag_started() {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }

        ui.horizontal_centered(|ui| {
            ui.add_space(4.0);
            logo_degradado(ui, 24.0);
            ui.add_space(4.0);
            ui.label(negrita(crate::NOMBRE).size(14.5));
            ui.label(RichText::new("NexWin11").size(11.5).color(c_tenue()));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if boton_ventana(ui, BotonVentana::Cerrar) {
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
                let tipo = if maximizada { BotonVentana::Restaurar } else { BotonVentana::Maximizar };
                if boton_ventana(ui, tipo) {
                    ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximizada));
                }
                if boton_ventana(ui, BotonVentana::Minimizar) {
                    ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
                }
            });
        });
    }
}

/// Cuadrado con degradado violeta→cian y el rayo: la marca de la app en NexWin.
pub(crate) fn logo_degradado(ui: &mut egui::Ui, tam: f32) {
    let (r, _) = ui.allocate_exact_size(Vec2::splat(tam), Sense::hover());
    let p = ui.painter();
    let a = ACENTOS[ACENTO_NEXWIN].1;
    let b = CIAN_NEXWIN;
    let mut m = Mesh::default();
    m.colored_vertex(r.left_top(), a);
    m.colored_vertex(r.right_top(), lerp(a, b, 0.5));
    m.colored_vertex(r.right_bottom(), b);
    m.colored_vertex(r.left_bottom(), lerp(a, b, 0.5));
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    // Recorta las esquinas pintando un marco redondeado del color de fondo encima.
    p.add(Shape::mesh(m));
    p.rect_stroke(r.expand(1.5), (tam * 0.3) as u8, Stroke::new(3.0, c_lateral()), egui::StrokeKind::Inside);
    p.text(r.center(), Align2::CENTER_CENTER, icono::LIGHTNING, FontId::proportional(tam * 0.56), Color32::WHITE);
}

fn lerp(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

fn boton_ventana(ui: &mut egui::Ui, tipo: BotonVentana) -> bool {
    let (r, resp) = ui.allocate_exact_size(Vec2::new(40.0, 28.0), Sense::click());
    let encima = resp.hovered();
    let p = ui.painter();
    if encima {
        p.rect_filled(r, 7, if tipo == BotonVentana::Cerrar { ROJO } else { c_borde() });
    }
    let c = r.center();
    let s = Stroke::new(1.5, if encima { Color32::WHITE } else { c_suave() });
    match tipo {
        BotonVentana::Cerrar => {
            p.line_segment([c + Vec2::new(-5.0, -5.0), c + Vec2::new(5.0, 5.0)], s);
            p.line_segment([c + Vec2::new(-5.0, 5.0), c + Vec2::new(5.0, -5.0)], s);
        }
        BotonVentana::Minimizar => {
            p.line_segment([c + Vec2::new(-6.0, 0.0), c + Vec2::new(6.0, 0.0)], s);
        }
        BotonVentana::Maximizar => {
            p.rect_stroke(Rect::from_center_size(c, Vec2::splat(10.0)), 2, s, egui::StrokeKind::Middle);
        }
        BotonVentana::Restaurar => {
            p.rect_stroke(Rect::from_center_size(c + Vec2::new(-1.5, 1.5), Vec2::splat(8.0)), 2, s, egui::StrokeKind::Middle);
            p.line_segment([c + Vec2::new(-1.5, -4.5), c + Vec2::new(5.5, -4.5)], s);
            p.line_segment([c + Vec2::new(5.5, -4.5), c + Vec2::new(5.5, 2.5)], s);
        }
    }
    let nombre = match tipo {
        BotonVentana::Cerrar => "Cerrar",
        BotonVentana::Minimizar => "Minimizar",
        BotonVentana::Maximizar => "Maximizar",
        BotonVentana::Restaurar => "Restaurar",
    };
    resp.on_hover_text(crate::i18n::t(nombre)).clicked()
}

/// Dirección de cambio de tamaño si el puntero está a `margen` px o menos de un borde.
pub(crate) fn direccion_borde(ventana: Rect, pos: Pos2, margen: f32) -> Option<ResizeDirection> {
    if !ventana.expand(1.0).contains(pos) {
        return None;
    }
    let izq = pos.x - ventana.left() <= margen;
    let der = ventana.right() - pos.x <= margen;
    let arr = pos.y - ventana.top() <= margen;
    let aba = ventana.bottom() - pos.y <= margen;
    Some(match (arr, aba, izq, der) {
        (true, _, true, _) => ResizeDirection::NorthWest,
        (true, _, _, true) => ResizeDirection::NorthEast,
        (_, true, true, _) => ResizeDirection::SouthWest,
        (_, true, _, true) => ResizeDirection::SouthEast,
        (true, ..) => ResizeDirection::North,
        (_, true, ..) => ResizeDirection::South,
        (_, _, true, _) => ResizeDirection::West,
        (_, _, _, true) => ResizeDirection::East,
        _ => return None,
    })
}

/// Sin el marco de Windows no hay bordes para estirar: los ponemos a mano (5 px).
pub(crate) fn bordes_redimensionables(ctx: &egui::Context) {
    if ctx.input(|i| i.viewport().maximized.unwrap_or(false)) {
        return;
    }
    let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else { return };
    let Some(dir) = direccion_borde(ctx.content_rect(), pos, 5.0) else { return };
    let cursor = match dir {
        ResizeDirection::North | ResizeDirection::South => CursorIcon::ResizeVertical,
        ResizeDirection::East | ResizeDirection::West => CursorIcon::ResizeHorizontal,
        ResizeDirection::NorthWest | ResizeDirection::SouthEast => CursorIcon::ResizeNwSe,
        ResizeDirection::NorthEast | ResizeDirection::SouthWest => CursorIcon::ResizeNeSw,
    };
    ctx.set_cursor_icon(cursor);
    if ctx.input(|i| i.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detecta_bordes_y_esquinas() {
        let v = Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 700.0));
        assert!(direccion_borde(v, Pos2::new(500.0, 350.0), 5.0).is_none());
        assert_eq!(direccion_borde(v, Pos2::new(2.0, 2.0), 5.0), Some(ResizeDirection::NorthWest));
        assert_eq!(direccion_borde(v, Pos2::new(998.0, 698.0), 5.0), Some(ResizeDirection::SouthEast));
        assert_eq!(direccion_borde(v, Pos2::new(998.0, 300.0), 5.0), Some(ResizeDirection::East));
        assert_eq!(direccion_borde(v, Pos2::new(400.0, 699.0), 5.0), Some(ResizeDirection::South));
        assert!(direccion_borde(v, Pos2::new(1200.0, 300.0), 5.0).is_none());
    }
}
