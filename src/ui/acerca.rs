use crate::app::*;
use crate::tema::{icono, *};
use crate::i18n::t;
use crate::{motor, sistema_app::{self, Actualizacion}};
use eframe::egui::{self, Align, Layout, RichText, Vec2};

impl App {
    pub(crate) fn acerca(&mut self, ui: &mut egui::Ui) {
        tarjeta().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.add(egui::Image::from_bytes("bytes://nexos-window.png", crate::LOGO_PNG)
                    .fit_to_exact_size(Vec2::splat(52.0)));
                ui.vertical(|ui| {
                    ui.label(negrita(format!("{} {}", crate::NOMBRE, env!("CARGO_PKG_VERSION"))).size(20.0));
                    ui.label(RichText::new("Autor: David").color(c_acento()));
                });
            });
            ui.add_space(10.0);
            for (ico, t) in [
                (icono::SPARKLE, "Código propio en Rust. Solo usa comandos oficiales de Windows: reg, powercfg y PowerShell."),
                (icono::DESHACER, "Antes del primer cambio crea el punto de restauración \"Pre-Optimizacion-Pro\"."),
                (icono::LISTA, "Cada ajuste guarda su valor anterior para poder revertirlo, incluso tras reiniciar."),
                (icono::SHIELD_CHECK, "No toca Defender, Windows Update, Xbox, Office, WSL ni tu adaptador de red."),
                (icono::MEMORY, "Sin \"limpiar RAM\" a la fuerza: Windows ya gestiona la memoria por sí mismo."),
            ] {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(ico).color(c_acento()));
                    ui.label(suave(t));
                });
            }
            ui.add_space(8.0);
            separador(ui);
            fila(ui, "Diario de cambios", &motor::ruta_diario().display().to_string());
        });
        ui.add_space(12.0);
        tarjeta().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                insignia(ui, icono::ACTUALIZAR, c_acento(), 40.0);
                ui.vertical(|ui| {
                    ui.label(negrita(t("Actualizaciones")).size(16.0));
                    ui.label(suave("Licencia MIT. Revisa una versión y su código antes de instalarla.").size(12.5));
                });
            });
            ui.add_space(8.0);
            let revision = match &self.actualizacion {
                Some(Actualizacion::Nueva { version, url }) => Some((version.clone(), Some(url.clone()))),
                Some(Actualizacion::AlDia(v)) => Some((v.clone(), None)),
                _ => None,
            };
            ui.horizontal_wrapped(|ui| {
                if ui.add_enabled(!self.comprobando_version, egui::Button::new(t("Buscar ahora"))).clicked() {
                    self.buscar_actualizacion();
                }
                if self.comprobando_version { ui.spinner(); }
                if sistema_app::codigo_local_disponible() &&
                    boton(ui, icono::GITHUB, t("Abrir código local")).clicked()
                {
                    if let Err(e) = sistema_app::abrir_codigo_local() {
                        self.canal.log(format!("{}: {e}", t("No se ha podido abrir el código local")));
                    }
                }
                if let Some((version, url)) = &revision {
                    if boton(ui, icono::GITHUB, t("Código de esta versión")).clicked() {
                        if let Err(e) = sistema_app::abrir_codigo_version(version) { self.canal.log(e); }
                    }
                    if let Some(url) = url {
                        if boton_primario(ui, icono::DESCARGA, t("Descargar")).clicked() {
                            ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                        }
                    }
                }
            });
            let estado = match &self.actualizacion {
                Some(Actualizacion::RepositorioNoDisponible) => "El repositorio de actualizaciones aún no está disponible.".to_owned(),
                Some(Actualizacion::SinPublicar) => t("Aún no hay versiones publicadas en GitHub.").to_owned(),
                Some(Actualizacion::Error(e)) => e.clone(),
                Some(Actualizacion::AlDia(v)) => format!("Versión actual: {v}"),
                Some(Actualizacion::Nueva { version, .. }) => format!("Versión publicada disponible: {version}"),
                None => String::new(),
            };
            if !estado.is_empty() { ui.label(suave(estado).size(12.0)); }
        });
        ui.add_space(12.0);
        tarjeta().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                insignia(ui, icono::CORAZON, ROSA, 40.0);
                ui.vertical(|ui| {
                    ui.label(negrita("Créditos y agradecimientos").size(16.0));
                    ui.label(suave("Proyectos de código abierto que han hecho posible NexosOptimatus o le han servido de inspiración.").size(12.5));
                });
            });
            ui.add_space(8.0);
            for (nombre, autor, licencia, uso, url) in CREDITOS {
                separador(ui);
                ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 0.0), Layout::right_to_left(Align::Center), |ui| {
                    if boton(ui, icono::GITHUB, "Abrir").clicked() {
                        ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                    }
                    ui.add_space(8.0);
                    ui.with_layout(Layout::left_to_right(Align::Min), |ui| {
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(negrita(nombre).size(13.5));
                                ui.label(RichText::new(format!("· {autor}")).size(12.0).color(c_suave()));
                                pastilla(ui, licencia, VIOLETA);
                            });
                            ui.label(suave(uso).size(12.0));
                        });
                    });
                });
            }
        });
        ui.add_space(12.0);
        tarjeta().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                insignia(ui, icono::APLAUSO, AMBAR, 40.0);
                ui.vertical(|ui| {
                    ui.label(negrita(t("Apoyar a David")).size(16.0));
                    ui.label(suave("Donación voluntaria. No desbloquea funciones y no es necesaria para usar Nexos.").size(12.5));
                    ui.horizontal_wrapped(|ui| {
                        ui.hyperlink_to("Ko-fi", sistema_app::KOFI);
                        ui.hyperlink_to("PayPal", "https://paypal.me/pilahito");
                    });
                });
            });
        });
    }
}

/// (proyecto, autor, licencia, para qué se usa, enlace)
const CREDITOS: [(&str, &str, &str, &str, &str); 7] = [
    ("CompactGUI", "IridiumIO", "GPL-3.0", "Inspiró la sección Compresión. NexosOptimatus usa código propio sobre compact.exe de Windows.", "https://github.com/IridiumIO/CompactGUI"),
    ("PresentMon", "Intel (GameTechDev)", "MIT", "Medición de FPS en la sección Juegos: se incluye su programa de consola sin cambios.", "https://github.com/GameTechDev/PresentMon"),
    ("WinUtil", "Chris Titus Tech", "MIT", "Origen de parte de los ajustes y de la lista de 239 apps de Instalar apps (licencia MIT).", "https://github.com/ChrisTitusTech/winutil"),
    ("AtlasOS", "Atlas-OS", "GPL-3.0", "Idea original del proyecto: optimizar Windows sin romper lo esencial.", "https://github.com/Atlas-OS/Atlas"),
    ("egui / eframe", "emilk", "MIT / Apache-2.0", "La interfaz gráfica de toda la app.", "https://github.com/emilk/egui"),
    ("Inter", "Rasmus Andersson", "OFL-1.1", "Tipografía de la interfaz.", "https://github.com/rsms/inter"),
    ("Phosphor Icons", "Phosphor", "MIT", "Iconos de la interfaz.", "https://github.com/phosphor-icons/core"),
];

