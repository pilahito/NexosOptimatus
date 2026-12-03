//! Vistas de la interfaz, una por zona. El estado y la lógica viven en `app.rs`.

mod acerca;
mod ajustes;
mod cabecera;
mod compresion;
mod configuracion;
mod consola_dock;
mod debloat;
mod dialogo;
mod fps;
mod hardware;
mod instalar;
mod juegos;
mod limpieza;
mod panel;
mod sidebar;
mod utilidades;
mod ventana;

pub(crate) use self::juegos::*;
pub(crate) use self::ventana::{bordes_redimensionables, logo_degradado, ALTO_BARRA};
