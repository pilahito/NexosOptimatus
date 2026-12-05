//! NexosOptimatus (antes TITAN Optimizer) — optimizador propio de Windows 11, autor David.
// En versión release no se abre la consola negra junto a la ventana.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod apps_winget;
mod arranque;
mod catalogo;
mod compresion;
mod config;
mod debloat;
mod diagnostico;
mod diagnostico_rendimiento;
mod fps;
mod hardware;
mod herramientas;
mod i18n;
mod informe;
mod iconos;
mod juegos;
mod limpieza;
mod memoria;
mod monitor;
mod motor;
mod perfiles;
mod restauracion;
mod sistema;
mod sistema_app;
mod tema;
mod winget;
mod ui;

use eframe::egui;

/// Nombre visible de la app. Los datos siguen en %LOCALAPPDATA%\\TitanOptimizer para no perder el registro de cambios.
pub const NOMBRE: &str = "NexosOptimatus";
pub(crate) const LOGO_PNG: &[u8] = include_bytes!("../assets/nexos-window.png");

fn main() -> eframe::Result {
    // Con el tema NexWin la ventana no lleva el marco de Windows: dibuja su propia barra de título (ui/ventana.rs).
    let nexwin = config::cargar().tema == tema::TEMA_NEXWIN;
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(NOMBRE)
        .with_inner_size([1220.0, 800.0])
        .with_min_inner_size([980.0, 620.0])
        .with_decorations(!nexwin);
    if let Ok(png) = image::load_from_memory(LOGO_PNG) {
        let rgba = png.into_rgba8();
        let (width, height) = rgba.dimensions();
        viewport = viewport.with_icon(egui::IconData { rgba: rgba.into_raw(), width, height });
    }
    let opciones = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(NOMBRE, opciones, Box::new(|cc| Ok(Box::new(app::App::new(cc)))))
}
