use crate::app::*;
use crate::debloat;
use crate::catalogo::AJUSTES;
use crate::tema::{icono, *};
use eframe::egui::{self, Align, Layout};

impl App {
    pub(crate) fn dialogo(&mut self, ctx: &egui::Context) {
        let Some(conf) = &self.confirmar else { return };
        let (ico, color, titulo, texto) = match conf {
            Confirmar::Preset(p) => (
                icono::SHIELD_CHECK,
                c_acento(),
                format!("Aplicar {}", nombre_preset(*p)),
                format!(
                    "Se activarán {} ajustes. Antes se creará el punto de restauración si la casilla está marcada.",
                    AJUSTES.iter().filter(|a| en_preset(a, *p)).count()
                ),
            ),
            Confirmar::InstalarApps => (
                icono::DESCARGA,
                c_acento(),
                format!("Instalar {} apps", self.apps_sel.len()),
                "Se instalarán con winget, una tras otra y sin ventanas. Aceptas las licencias de cada programa. Puedes seguir usando la app mientras tanto.".into(),
            ),
            Confirmar::DesinstalarApp(id) => (
                icono::TRASH,
                ROJO,
                format!("Desinstalar {}", crate::apps_winget::APPS.iter().find(|a| a.id == *id).map(|a| a.nombre).unwrap_or(id)),
                "Se desinstalará con winget. Tus archivos personales no se tocan, pero la configuración del programa puede perderse.".into(),
            ),
            Confirmar::ActualizarApp(id) => (
                icono::ACTUALIZAR,
                c_acento(),
                format!("Actualizar {}", crate::apps_winget::APPS.iter().find(|a| a.id == *id).map(|a| a.nombre).unwrap_or(id)),
                "WinGet solo buscará e instalará la versión disponible de esta app. Guarda tu trabajo antes de continuar: el instalador podría cerrar el programa.".into(),
            ),
            Confirmar::ActualizarApps => (
                icono::ACTUALIZAR,
                c_acento(),
                "Actualizar todas las apps".into(),
                "winget actualizará todo lo que tenga versión nueva, sin ventanas. Algunos programas abiertos pueden cerrarse para actualizarse.".into(),
            ),
            Confirmar::RevertirTodo => (icono::DESHACER, AMBAR, "Revertir todo".into(), "Todos los ajustes aplicados con esta app volverán a su valor anterior.".into()),
            Confirmar::QuitarApp(i) => (
                icono::TRASH,
                ROJO,
                format!("Quitar {}", debloat::APPS[*i].titulo),
                "Se quitará solo para tu usuario. Podrás reinstalarla desde Microsoft Store.".into(),
            ),
            Confirmar::Comprimir(_, nombre) => (
                icono::ARCHIVO_ZIP,
                c_acento(),
                format!("Comprimir {nombre}"),
                format!(
                    "Se comprimirá con {}. Puede tardar varios minutos y usar bastante CPU. No abras el juego mientras tanto. Se puede deshacer con Descomprimir.",
                    self.comp_alg.nombre()
                ),
            ),
            Confirmar::Limpiar => (
                icono::BROOM,
                VERDE,
                "Limpiar archivos".into(),
                "Se borrarán los archivos seleccionados con más de 24 h. Los que estén en uso se saltan.".into(),
            ),
        };
        let mut respuesta = None;
        egui::Modal::new(egui::Id::unique("titan-confirmar")).show(ctx, |ui| {
            ui.set_width(400.0);
            ui.horizontal(|ui| {
                insignia(ui, ico, color, 40.0);
                ui.label(negrita(titulo).size(18.0));
            });
            ui.add_space(8.0);
            ui.label(suave(texto));
            ui.add_space(14.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if boton_primario(ui, "", "Aceptar").clicked() {
                    respuesta = Some(true);
                }
                if boton(ui, "", "Cancelar").clicked() {
                    respuesta = Some(false);
                }
            });
        });
        if let Some(r) = respuesta {
            let conf = self.confirmar.take();
            if r {
                match conf {
                    Some(Confirmar::Preset(p)) => self.aplicar_preset(p),
                    Some(Confirmar::RevertirTodo) => self.revertir_todo(),
                    Some(Confirmar::QuitarApp(i)) => self.quitar_app(i),
                    Some(Confirmar::Limpiar) => self.limpiar(),
                    Some(Confirmar::InstalarApps) => self.instalar_apps(),
                    Some(Confirmar::DesinstalarApp(id)) => self.desinstalar_app(id),
                    Some(Confirmar::ActualizarApp(id)) => self.actualizar_app(id),
                    Some(Confirmar::ActualizarApps) => self.actualizar_apps(),
                    Some(Confirmar::Comprimir(r, n)) => self.comprimir_carpeta(r, n),
                    None => {}
                }
            }
        }
    }
}
