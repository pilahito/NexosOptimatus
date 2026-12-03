use crate::app::*;
use crate::i18n::t;
use crate::catalogo::{Ajuste, Categoria, AJUSTES};
use crate::tema::{icono, *};
use eframe::egui::{self, Align, Align2, Color32, CornerRadius, FontId, Frame, Layout, Pos2, RichText, Sense, Stroke, Vec2};

impl App {
    pub(crate) fn lateral(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if es_nexwin() {
                crate::ui::logo_degradado(ui, 38.0);
            } else {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(38.0), Sense::hover());
                let p = ui.painter();
                p.rect_filled(r, CornerRadius::same(11), c_acento());
                p.rect_filled(r, CornerRadius::same(11), VIOLETA.gamma_multiply(0.35));
                p.text(r.center(), Align2::CENTER_CENTER, icono::LIGHTNING, FontId::proportional(21.0), Color32::WHITE);
            }
            ui.add_space(4.0);
            ui.vertical(|ui| {
                ui.add_space(1.0);
                ui.label(negrita("NEXOS").size(18.0));
                let sub = if es_nexwin() { CIAN_NEXWIN } else { c_acento() };
                ui.label(RichText::new("OPTIMATUS").size(10.5).color(sub));
            });
        });
        ui.add_space(12.0);

        let alto = (ui.available_height() - 58.0).max(100.0);
        egui::ScrollArea::vertical().id_salt("menu").max_height(alto).auto_shrink([false, true]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            let grupo = |ui: &mut egui::Ui, t: &str| {
                ui.add_space(6.0);
                ui.label(RichText::new(t).size(10.5).color(c_tenue()));
                ui.add_space(2.0);
            };
            grupo(ui, t("GENERAL"));
            self.item(ui, Seccion::Panel, icono::GAUGE, "Panel", None);
            self.item(ui, Seccion::Presets, icono::SLIDERS, "Modos", None);
            self.item(ui, Seccion::Info, icono::INFO, "Información", None);
            grupo(ui, t("SISTEMA"));
            for c in Categoria::MENU {
                let total = AJUSTES.iter().filter(|a| a.cat == c).count();
                let activos = if c == Categoria::Servicios {
                    AJUSTES.iter().filter(|a| a.cat == c && self.servicio_desactivado(a)).count()
                } else {
                    AJUSTES.iter().filter(|a| a.cat == c && self.estados.get(a.id) == Some(&Estado::Activo)).count()
                };
                self.item(ui, Seccion::Cat(c), estilo_categoria(c).0, c.nombre(), Some(format!("{activos}/{total}")));
            }
            grupo(ui, t("UTILIDADES"));
            self.item(ui, Seccion::Limpieza, icono::BROOM, "Limpieza", None);
            self.item(ui, Seccion::Compresion, icono::ARCHIVO_ZIP, "Compresión", None);
            self.item(ui, Seccion::Arranque, icono::POWER, "Arranque", None);
            self.item(ui, Seccion::Apps, icono::PACKAGE, "Debloat", None);
            self.item(ui, Seccion::Instalar, icono::DESCARGA, "Instalar apps", None);
            self.item(ui, Seccion::Juegos, icono::GAME_CONTROLLER, "Lanzador de juegos", None);
            self.item(ui, Seccion::Herramientas, icono::WRENCH, "Herramientas", None);
            grupo(ui, t("APLICACIÓN"));
            self.item(ui, Seccion::Configuracion, icono::GEAR_SIX, "Configuración", None);
            self.item(ui, Seccion::Acerca, icono::SPARKLE, "Acerca de", None);
        });
        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            Frame::new().fill(c_tarjeta()).stroke(Stroke::new(1.0, c_borde())).corner_radius(10).inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    insignia(ui, icono::USUARIO, c_acento(), 26.0);
                    ui.vertical(|ui| {
                        ui.label(negrita("David").size(13.0));
                        let (t, c) = match self.admin {
                            Some(true) => (t("Administrador"), VERDE),
                            Some(false) => (t("Usuario estándar"), AMBAR),
                            None => (t("Comprobando…"), c_suave()),
                        };
                        ui.label(RichText::new(t).size(11.0).color(c));
                    });
                });
            });
        });
    }

    pub(crate) fn servicio_desactivado(&self, a: &Ajuste) -> bool {
        a.cambios
            .first()
            .and_then(|c| c.clave_servicio())
            .and_then(|n| self.servicios.get(&n.to_lowercase()))
            .is_some_and(|v| v.eq_ignore_ascii_case("Disabled"))
    }

    pub(crate) fn item(&mut self, ui: &mut egui::Ui, s: Seccion, ico: &str, texto: &'static str, extra: Option<String>) {
        let texto = t(texto);
        let sel = self.sec == s;
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 28.0), Sense::click());
        let p = ui.painter();
        if sel {
            p.rect_filled(rect, CornerRadius::same(8), c_acento().gamma_multiply(0.16));
            let barra = egui::Rect::from_min_size(Pos2::new(rect.left(), rect.top() + 7.0), Vec2::new(3.0, rect.height() - 14.0));
            p.rect_filled(barra, CornerRadius::same(2), c_acento());
        } else if resp.hovered() {
            p.rect_filled(rect, CornerRadius::same(8), c_tarjeta());
        }
        let color = if sel || resp.hovered() { c_texto() } else { c_suave() };
        let color_ico = if sel { c_acento() } else { color };
        p.text(Pos2::new(rect.left() + 14.0, rect.center().y), Align2::LEFT_CENTER, ico, FontId::proportional(16.0), color_ico);
        p.text(Pos2::new(rect.left() + 40.0, rect.center().y), Align2::LEFT_CENTER, texto, FontId::proportional(13.5), color);
        if let Some(e) = extra {
            p.text(Pos2::new(rect.right() - 8.0, rect.center().y), Align2::RIGHT_CENTER, e, FontId::proportional(11.0), c_tenue());
        }
        if resp.clicked() {
            self.sec = s;
            self.filtro.clear();
            self.busqueda.clear();
            self.filtro_estado = 0;
        }
    }
}
