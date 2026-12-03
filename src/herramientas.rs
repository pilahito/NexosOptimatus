//! Herramientas de mantenimiento: reparaciones oficiales de Windows y accesos directos.
//! Todas son comandos de Microsoft; ninguna cambia ajustes por su cuenta.

use crate::sistema::{ejecutar, powershell};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Accion {
    PuntoRestauracion,
    Sfc,
    DismReparar,
    DismComprobar,
    ComprobarDisco,
    VaciarDns,
    ContadoresRendimiento,
    LiberarRam(crate::memoria::Modo),
    Abrir(&'static str, &'static [&'static str]),
    AbrirLocal(&'static str, &'static [&'static str]),
}

impl Accion {
    pub fn es_acceso(self) -> bool {
        matches!(self, Self::Abrir(..) | Self::AbrirLocal(..))
    }
}

pub struct Herramienta {
    pub id: &'static str,
    pub titulo: &'static str,
    pub desc: &'static str,
    pub duracion: &'static str,
    pub aviso: Option<&'static str>,
    pub accion: Accion,
}

pub static HERRAMIENTAS: &[Herramienta] = &[
    Herramienta { id: "dxdiag", titulo: "Diagnóstico de DirectX", desc: "Comprueba la versión de DirectX, los controladores de vídeo y los dispositivos de audio. Abre DxDiag sin verificar firmas en línea.",
        duracion: "abre una ventana", aviso: None, accion: Accion::AbrirLocal(r"System32\dxdiag.exe", &["/whql:off"]) },
    Herramienta { id: "graficos-windows", titulo: "Gráficos por juego", desc: "Abre los gráficos de Windows para consultar o elegir la GPU de cada juego, si el equipo admite esta opción.",
        duracion: "abre Configuración", aviso: None, accion: Accion::AbrirLocal("explorer.exe", &["ms-settings:display-advancedgraphics"]) },
    Herramienta { id: "pantalla-windows", titulo: "Pantalla y frecuencia", desc: "Abre Pantalla de Windows. En Pantalla avanzada puedes consultar los Hz de cada monitor.",
        duracion: "abre Configuración", aviso: None, accion: Accion::AbrirLocal("explorer.exe", &["ms-settings:display"]) },
    Herramienta { id: "informacion-sistema", titulo: "Información del sistema", desc: "Consulta el modelo de placa, la versión del BIOS y los componentes que reconoce Windows.",
        duracion: "abre una ventana", aviso: None, accion: Accion::AbrirLocal(r"System32\msinfo32.exe", &[]) },
    Herramienta { id: "punto", titulo: "Crear punto de restauración", desc: "Guarda el estado actual para poder volver a él si algo falla.",
        duracion: "1 min", aviso: None, accion: Accion::PuntoRestauracion },
    Herramienta { id: "ram-espera", titulo: "Liberar memoria en espera", desc: "Vacía la caché de RAM que Windows guarda y a veces no suelta a tiempo. Ayuda con los tirones en juegos (lo mismo que ISLC).",
        duracion: "segundos", aviso: None, accion: Accion::LiberarRam(crate::memoria::Modo::Espera) },
    Herramienta { id: "ram-procesos", titulo: "Vaciar memoria de procesos", desc: "Recorta la RAM que usa cada programa abierto. Libera mucho, pero las apps tardan un momento en volver a cargar.",
        duracion: "segundos", aviso: Some("No lo uses con un juego abierto: puede dar tirones."), accion: Accion::LiberarRam(crate::memoria::Modo::Procesos) },
    Herramienta { id: "sfc", titulo: "Reparar archivos del sistema (SFC)", desc: "Comprueba los archivos de Windows y repara los dañados.",
        duracion: "10-20 min", aviso: None, accion: Accion::Sfc },
    Herramienta { id: "dism-comprobar", titulo: "Comprobar imagen de Windows (DISM)", desc: "Mira si el almacén de componentes de Windows está dañado. Solo lee.",
        duracion: "1-5 min", aviso: None, accion: Accion::DismComprobar },
    Herramienta { id: "dism", titulo: "Reparar imagen de Windows (DISM)", desc: "Descarga de Windows Update las piezas dañadas y las repone. Úsalo si SFC no puede reparar.",
        duracion: "10-30 min", aviso: Some("Necesita internet."), accion: Accion::DismReparar },
    Herramienta { id: "chkdsk", titulo: "Comprobar disco C:", desc: "Busca errores en el sistema de archivos sin reiniciar ni bloquear el disco.",
        duracion: "1-5 min", aviso: None, accion: Accion::ComprobarDisco },
    Herramienta { id: "dns", titulo: "Vaciar caché DNS", desc: "Borra las direcciones web guardadas. Útil si una página no carga. No toca tu adaptador de red.",
        duracion: "segundos", aviso: None, accion: Accion::VaciarDns },
    Herramienta { id: "contadores", titulo: "Reparar contadores de rendimiento", desc: "Reconstruye los contadores que usan el Administrador de tareas y el Monitor de rendimiento.",
        duracion: "segundos", aviso: None, accion: Accion::ContadoresRendimiento },
    Herramienta { id: "resmon", titulo: "Monitor de recursos", desc: "Herramienta de Windows: qué usa CPU, disco, red y memoria en detalle.",
        duracion: "abre una ventana", aviso: None, accion: Accion::Abrir("resmon", &[]) },
    Herramienta { id: "eventos", titulo: "Visor de eventos", desc: "Registros de Windows: errores, avisos y pantallazos azules.",
        duracion: "abre una ventana", aviso: None, accion: Accion::Abrir("eventvwr", &[]) },
    Herramienta { id: "fiabilidad", titulo: "Monitor de fiabilidad", desc: "Historial visual de cierres de apps, errores e instalaciones día a día.",
        duracion: "abre una ventana", aviso: None, accion: Accion::Abrir("perfmon", &["/rel"]) },
    Herramienta { id: "restaurar", titulo: "Restaurar sistema", desc: "Asistente de Windows para volver a un punto de restauración anterior.",
        duracion: "abre una ventana", aviso: None, accion: Accion::Abrir("rstrui", &[]) },
];

/// SFC y DISM escriben en UTF-16 cuando su salida se redirige; se limpian los nulos.
pub fn limpiar_salida(t: &str) -> String {
    t.replace(['\0', '\r'], "")
}

/// Últimas líneas con contenido, para mostrar el resultado en el registro.
pub fn resumen(t: &str, n: usize) -> String {
    let lineas: Vec<&str> = t
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.chars().all(|c| c == '=' || c == '[' || c == ']' || c == '.' || c == '%' || c.is_ascii_digit() || c == ' '))
        .collect();
    lineas[lineas.len().saturating_sub(n)..].join(" · ")
}

#[cfg(windows)]
fn abrir_herramienta_local(ruta: &str, args: &[&str]) -> Result<String, String> {
    use std::{os::windows::process::CommandExt, path::PathBuf, process::Command};

    // Los destinos y parámetros vienen exclusivamente del catálogo. No usar PATH ni un intérprete.
    let windows = std::env::var_os("SystemRoot").map(PathBuf::from)
        .filter(|ruta| ruta.is_absolute())
        .ok_or_else(|| "No se encontró la carpeta de Windows.".to_owned())?;
    Command::new(windows.join(ruta))
        .args(args)
        .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
        .spawn()
        .map(|_| "solicitud de apertura enviada.".to_owned())
        .map_err(|e| format!("No se pudo abrir la herramienta de Windows: {e}"))
}

#[cfg(not(windows))]
fn abrir_herramienta_local(_: &str, _: &[&str]) -> Result<String, String> {
    Err("Este acceso directo solo está disponible en Windows.".into())
}

pub fn ejecutar_herramienta(h: &Herramienta) -> Result<String, String> {
    let (ok, texto) = match h.accion {
        Accion::PuntoRestauracion => return crate::restauracion::crear(),
        Accion::Sfc => {
            let s = ejecutar("sfc", &["/scannow"]);
            (s.ok, s.texto)
        }
        Accion::DismComprobar => {
            let s = ejecutar("DISM", &["/Online", "/Cleanup-Image", "/ScanHealth"]);
            (s.ok, s.texto)
        }
        Accion::DismReparar => {
            let s = ejecutar("DISM", &["/Online", "/Cleanup-Image", "/RestoreHealth"]);
            (s.ok, s.texto)
        }
        Accion::ComprobarDisco => {
            let s = ejecutar("chkdsk", &["C:", "/scan"]);
            (s.ok, s.texto)
        }
        Accion::VaciarDns => {
            let s = powershell("Clear-DnsClientCache; 'Caché DNS vaciada.'");
            (s.ok, s.texto)
        }
        Accion::ContadoresRendimiento => {
            let s = ejecutar("lodctr", &["/r"]);
            (s.ok, s.texto)
        }
        Accion::LiberarRam(modo) => {
            let ganado = crate::memoria::liberar(modo)?;
            let (libre, total) = crate::memoria::estado();
            return Ok(format!(
                "+{} libres · ahora {} de {} libres.",
                crate::limpieza::tamano(ganado),
                crate::limpieza::tamano(libre),
                crate::limpieza::tamano(total)
            ));
        }
        Accion::AbrirLocal(ruta, args) => return abrir_herramienta_local(ruta, args),
        Accion::Abrir(prog, args) => {
            let lista = args.iter().map(|a| format!("'{a}'")).collect::<Vec<_>>().join(",");
            let extra = if args.is_empty() { String::new() } else { format!(" -ArgumentList {lista}") };
            let s = powershell(&format!("Start-Process '{prog}'{extra}"));
            (s.ok, if s.ok { "abierto.".to_string() } else { s.texto })
        }
    };
    let r = resumen(&limpiar_salida(&texto), 2);
    if ok { Ok(if r.is_empty() { "terminado.".into() } else { r }) } else { Err(if r.is_empty() { "falló sin mensaje.".into() } else { r }) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limpia_utf16_de_sfc() {
        let t: String = "Inicio\r\n[===   100.0%==]\r\nProtección OK".chars().flat_map(|c| [c, '\0']).collect();
        let l = limpiar_salida(&t);
        assert_eq!(resumen(&l, 2), "Inicio · Protección OK");
    }

    #[test]
    fn accesos_nuevos_solo_abren_destinos_locales() {
        let local: Vec<_> = HERRAMIENTAS.iter().filter_map(|h| match h.accion {
            Accion::AbrirLocal(ruta, args) => {
                assert!(h.accion.es_acceso());
                Some((h.id, ruta, args))
            }
            _ => None,
        }).collect();
        assert_eq!(local, vec![
            ("dxdiag", r"System32\dxdiag.exe", &["/whql:off"][..]),
            ("graficos-windows", "explorer.exe", &["ms-settings:display-advancedgraphics"][..]),
            ("pantalla-windows", "explorer.exe", &["ms-settings:display"][..]),
            ("informacion-sistema", r"System32\msinfo32.exe", &[][..]),
        ]);
    }

    #[test]
    fn ids_unicos() {
        let mut v: Vec<&str> = HERRAMIENTAS.iter().map(|h| h.id).collect();
        v.sort();
        v.dedup();
        assert_eq!(v.len(), HERRAMIENTAS.len());
    }
}
