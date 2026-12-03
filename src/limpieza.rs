//! Limpieza de archivos temporales. Solo borra archivos con más de 24 h de antigüedad,
//! para no romper instaladores o programas que estén usando ahora sus temporales.

use crate::sistema::powershell;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

pub const EDAD_MINIMA: Duration = Duration::from_secs(24 * 3600);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tipo {
    /// Carpeta completa.
    Carpeta,
    /// Solo archivos cuyo nombre empieza por un prefijo.
    Prefijo(&'static str),
    /// Un único archivo (la ruta apunta al archivo).
    Archivo,
    /// Papelera de reciclaje (Clear-RecycleBin).
    Papelera,
    /// Caché de Optimización de distribución (Delete-DeliveryOptimizationCache).
    CacheEntregas,
    /// Componentes antiguos de Windows (DISM /StartComponentCleanup).
    Componentes,
}

pub const GRUPOS: [&str; 3] = ["Sistema", "Apps y juegos", "Avanzado"];

#[derive(Clone, Debug)]
pub struct Zona {
    pub grupo: &'static str,
    pub titulo: &'static str,
    pub aviso: Option<&'static str>,
    pub desc: &'static str,
    pub tipo: Tipo,
    pub ruta: Option<PathBuf>,
    pub marcada: bool,
    /// Bytes y archivos encontrados en el último análisis.
    pub bytes: Option<u64>,
    pub archivos: u64,
}

fn env(v: &str) -> Option<PathBuf> {
    std::env::var_os(v).map(PathBuf::from)
}

pub fn zonas() -> Vec<Zona> {
    let local = || env("LOCALAPPDATA");
    let win = || env("SystemRoot");
    let z = |grupo, titulo, desc, aviso, tipo, ruta, marcada| Zona { grupo, titulo, aviso, desc, tipo, ruta, marcada, bytes: None, archivos: 0 };
    vec![
        // ----- Sistema -----
        z("Sistema", "Temporales del usuario", "Carpeta TEMP de tu cuenta.", None, Tipo::Carpeta, env("TEMP"), true),
        z("Sistema", "Temporales de Windows", "C:\\Windows\\Temp.", None, Tipo::Carpeta, win().map(|p| p.join("Temp")), true),
        z("Sistema", "Caché de miniaturas", "Se regenera sola al abrir carpetas.", None, Tipo::Prefijo("thumbcache_"),
          local().map(|p| p.join("Microsoft").join("Windows").join("Explorer")), true),
        z("Sistema", "Caché de iconos", "Se regenera sola. Útil si ves iconos en blanco o equivocados.", None, Tipo::Prefijo("iconcache_"),
          local().map(|p| p.join("Microsoft").join("Windows").join("Explorer")), true),
        z("Sistema", "Informes de errores enviados", "Informes que Windows ya envió.", None, Tipo::Carpeta,
          env("ProgramData").map(|p| p.join("Microsoft").join("Windows").join("WER").join("ReportArchive")), true),
        z("Sistema", "Informes de errores en cola", "Informes pendientes de enviar.", None, Tipo::Carpeta,
          env("ProgramData").map(|p| p.join("Microsoft").join("Windows").join("WER").join("ReportQueue")), true),
        z("Sistema", "Registros de Windows", "Logs antiguos de instalación y mantenimiento.", None, Tipo::Carpeta, win().map(|p| p.join("Logs")), true),
        z("Sistema", "Volcados de memoria", "Archivos que Windows guarda tras un pantallazo azul.", None, Tipo::Carpeta, win().map(|p| p.join("Minidump")), true),
        z("Sistema", "Informes del núcleo (LiveKernelReports)", "Volcados de cuelgues de drivers. Pueden ocupar varios GB.", None, Tipo::Carpeta,
          win().map(|p| p.join("LiveKernelReports")), true),
        z("Sistema", "Volcados de apps", "Volcados de programas que se cerraron de golpe.", None, Tipo::Carpeta, local().map(|p| p.join("CrashDumps")), true),
        z("Sistema", "Restos de drivers NVIDIA", "Instaladores que NVIDIA deja descomprimidos en C:\\NVIDIA.", None, Tipo::Carpeta, Some(PathBuf::from(r"C:\NVIDIA")), true),
        z("Sistema", "Restos de drivers AMD", "Instaladores que AMD deja descomprimidos en C:\\AMD.", None, Tipo::Carpeta, Some(PathBuf::from(r"C:\AMD")), true),
        z("Sistema", "Descargas de Windows Update", "Instaladores ya usados. Update los vuelve a bajar si hacen falta.", None,
          Tipo::Carpeta, win().map(|p| p.join("SoftwareDistribution").join("Download")), false),
        z("Sistema", "Caché de Optimización de distribución", "Actualizaciones guardadas para compartir.", None, Tipo::CacheEntregas, None, true),
        z("Sistema", "Papelera de reciclaje", "Vacía la papelera de todas las unidades.", Some("Lo que haya en la papelera se pierde."), Tipo::Papelera, None, false),
        // ----- Apps y juegos -----
        z("Apps y juegos", "Caché de shaders de DirectX", "Shaders compilados por Windows. Se rehacen solos.",
          Some("La primera partida después puede dar algún tirón."), Tipo::Carpeta, local().map(|p| p.join("D3DSCache")), false),
        z("Apps y juegos", "Caché de shaders NVIDIA (DirectX)", "Shaders que guarda el controlador NVIDIA.",
          Some("La primera partida después puede dar algún tirón."), Tipo::Carpeta, local().map(|p| p.join("NVIDIA").join("DXCache")), false),
        z("Apps y juegos", "Caché de shaders NVIDIA (OpenGL)", "Shaders OpenGL (Minecraft usa OpenGL).",
          Some("La primera partida después puede dar algún tirón."), Tipo::Carpeta, local().map(|p| p.join("NVIDIA").join("GLCache")), false),
        z("Apps y juegos", "Caché de shaders NVIDIA (por driver)", "Ubicación que usan los drivers NVIDIA recientes.",
          Some("La primera partida después puede dar algún tirón."), Tipo::Carpeta,
          env("USERPROFILE").map(|p| p.join(r"AppData\LocalLow\NVIDIA\PerDriverVersion")), false),
        z("Apps y juegos", "Caché de shaders AMD", "Shaders DirectX que guarda el controlador AMD.",
          Some("La primera partida después puede dar algún tirón."), Tipo::Carpeta, local().map(|p| p.join(r"AMD\DxCache")), false),
        z("Apps y juegos", "Caché de shaders de Steam", "Shaders precompilados que Steam descarga para cada juego.",
          Some("Steam los vuelve a descargar o compilar; la primera partida puede tardar más."), Tipo::Carpeta,
          crate::juegos::steam_raiz().map(|p| p.join("steamapps").join("shadercache")), false),
        z("Apps y juegos", "Caché web de Steam", "Páginas de la tienda y la comunidad guardadas por Steam.", Some("Cierra Steam antes."), Tipo::Carpeta,
          local().map(|p| p.join(r"Steam\htmlcache")), false),
        z("Apps y juegos", "Registros de Epic Games", "Logs del launcher de Epic.", None, Tipo::Carpeta,
          local().map(|p| p.join(r"EpicGamesLauncher\Saved\Logs")), true),
        z("Apps y juegos", "Caché de Brave", "Páginas e imágenes guardadas. No borra historial ni sesiones.",
          Some("Cierra Brave antes para que se limpie entera."), Tipo::Carpeta,
          local().map(|p| p.join(r"BraveSoftware\Brave-Browser\User Data\Default\Cache\Cache_Data")), false),
        z("Apps y juegos", "Caché de Edge", "Páginas e imágenes guardadas. No borra historial ni sesiones.", None, Tipo::Carpeta,
          local().map(|p| p.join(r"Microsoft\Edge\User Data\Default\Cache\Cache_Data")), false),
        z("Apps y juegos", "Caché de Chrome", "Páginas e imágenes guardadas. No borra historial ni sesiones.", None, Tipo::Carpeta,
          local().map(|p| p.join(r"Google\Chrome\User Data\Default\Cache\Cache_Data")), false),
        z("Apps y juegos", "Caché de Discord", "Imágenes y vídeos guardados de los chats.", Some("Cierra Discord antes."), Tipo::Carpeta,
          env("APPDATA").map(|p| p.join(r"discord\Cache\Cache_Data")), false),
        z("Apps y juegos", "Caché de código de Discord", "Código de la app compilado. Se rehace al abrir Discord.", Some("Cierra Discord antes."), Tipo::Carpeta,
          env("APPDATA").map(|p| p.join(r"discord\Code Cache")), false),
        z("Apps y juegos", "Caché de Spotify", "Canciones guardadas al escucharlas (no las descargas sin conexión de la app de la Store).",
          Some("Cierra Spotify antes."), Tipo::Carpeta, local().map(|p| p.join(r"Spotify\Data")), false),
        // ----- Avanzado -----
        z("Avanzado", "Volcado de memoria completo", "C:\\Windows\\MEMORY.DMP, que Windows guarda tras un pantallazo azul grave. Puede ocupar tanto como tu RAM.",
          Some("Si estás investigando un pantallazo azul, guárdalo antes."), Tipo::Archivo, win().map(|p| p.join("MEMORY.DMP")), false),
        z("Avanzado", "Componentes antiguos de Windows", "DISM elimina versiones viejas de componentes ya sustituidos por actualizaciones.",
          Some("Tarda varios minutos. Después no se pueden desinstalar las actualizaciones ya instaladas."), Tipo::Componentes, None, false),
    ]
}

fn coincide(tipo: Tipo, ruta: &Path) -> bool {
    match tipo {
        Tipo::Prefijo(p) => ruta.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with(p)),
        _ => true,
    }
}

fn es_vieja(meta: &std::fs::Metadata, edad: Duration) -> bool {
    if edad.is_zero() {
        return true;
    }
    meta.modified()
        .ok()
        .and_then(|m| SystemTime::now().duration_since(m).ok())
        .is_some_and(|d| d >= edad)
}

/// Suma tamaño y número de archivos que se borrarían.
pub fn medir(raiz: &Path, tipo: Tipo, edad: Duration) -> (u64, u64) {
    if tipo == Tipo::Archivo {
        return match std::fs::symlink_metadata(raiz) {
            Ok(m) if m.is_file() && es_vieja(&m, edad) => (m.len(), 1),
            _ => (0, 0),
        };
    }
    let mut total = (0, 0);
    recorrer(raiz, tipo, edad, &mut |_, meta| {
        total.0 += meta.len();
        total.1 += 1;
    });
    total
}

/// Borra los archivos que cumplen el filtro y luego las carpetas vacías.
/// Devuelve (bytes liberados, archivos borrados, archivos que no se pudieron borrar).
pub fn limpiar(raiz: &Path, tipo: Tipo, edad: Duration) -> (u64, u64, u64) {
    if tipo == Tipo::Archivo {
        return match std::fs::symlink_metadata(raiz) {
            Ok(m) if m.is_file() && es_vieja(&m, edad) => {
                if std::fs::remove_file(raiz).is_ok() { (m.len(), 1, 0) } else { (0, 0, 1) }
            }
            _ => (0, 0, 0),
        };
    }
    let mut r = (0, 0, 0);
    recorrer(raiz, tipo, edad, &mut |ruta, meta| {
        if std::fs::remove_file(ruta).is_ok() {
            r.0 += meta.len();
            r.1 += 1;
        } else {
            r.2 += 1;
        }
    });
    if tipo == Tipo::Carpeta {
        borrar_vacias(raiz, raiz);
    }
    r
}

fn recorrer(dir: &Path, tipo: Tipo, edad: Duration, f: &mut dyn FnMut(&Path, &std::fs::Metadata)) {
    let Ok(entradas) = std::fs::read_dir(dir) else { return };
    for e in entradas.flatten() {
        let ruta = e.path();
        // symlink_metadata: no se siguen enlaces (evita salir de la carpeta por un junction).
        let Ok(meta) = std::fs::symlink_metadata(&ruta) else { continue };
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            if matches!(tipo, Tipo::Carpeta) {
                recorrer(&ruta, tipo, edad, f);
            }
        } else if coincide(tipo, &ruta) && es_vieja(&meta, edad) {
            f(&ruta, &meta);
        }
    }
}

fn borrar_vacias(dir: &Path, raiz: &Path) {
    let Ok(entradas) = std::fs::read_dir(dir) else { return };
    for e in entradas.flatten() {
        let ruta = e.path();
        if let Ok(meta) = std::fs::symlink_metadata(&ruta) {
            if meta.is_dir() && !meta.file_type().is_symlink() {
                borrar_vacias(&ruta, raiz);
            }
        }
    }
    if dir != raiz {
        let _ = std::fs::remove_dir(dir); // solo funciona si está vacía
    }
}

/// Ejecuta la limpieza de una zona y devuelve un texto para el registro.
pub fn ejecutar_zona(z: &Zona) -> String {
    match z.tipo {
        Tipo::Papelera => {
            let s = powershell("Clear-RecycleBin -Force -ErrorAction SilentlyContinue");
            if s.ok { format!("{}: vaciada.", z.titulo) } else { format!("{}: {}", z.titulo, s.texto.trim()) }
        }
        Tipo::CacheEntregas => {
            let s = powershell("Delete-DeliveryOptimizationCache -Force -ErrorAction Stop");
            if s.ok { format!("{}: borrada.", z.titulo) } else { format!("{}: {}", z.titulo, s.texto.trim()) }
        }
        Tipo::Componentes => {
            let s = crate::sistema::ejecutar("DISM", &["/Online", "/Cleanup-Image", "/StartComponentCleanup"]);
            let ultima = s.texto.replace('\0', "").lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("").trim().to_string();
            if s.ok { format!("{}: {}", z.titulo, ultima) } else { format!("ERROR en {}: {}", z.titulo, ultima) }
        }
        _ => match &z.ruta {
            Some(r) => {
                let (b, n, f) = limpiar(r, z.tipo, EDAD_MINIMA);
                let extra = if f > 0 { format!(", {f} en uso o protegidos") } else { String::new() };
                format!("{}: {} liberados en {n} archivos{extra}.", z.titulo, tamano(b))
            }
            None => format!("{}: ruta no disponible.", z.titulo),
        },
    }
}

pub fn tamano(b: u64) -> String {
    const U: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut v = b as f64;
    let mut i = 0;
    while v >= 1024.0 && i < U.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 { format!("{b} B") } else { format!("{v:.1} {}", U[i]) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn carpeta_prueba(nombre: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("titan-prueba-{nombre}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("sub").join("hondo")).unwrap();
        std::fs::write(d.join("a.tmp"), vec![0u8; 100]).unwrap();
        std::fs::write(d.join("thumbcache_1.db"), vec![0u8; 50]).unwrap();
        std::fs::write(d.join("sub").join("hondo").join("b.tmp"), vec![0u8; 25]).unwrap();
        d
    }

    #[test]
    fn mide_y_limpia_carpeta() {
        let d = carpeta_prueba("carpeta");
        assert_eq!(medir(&d, Tipo::Carpeta, Duration::ZERO), (175, 3));
        let (b, n, f) = limpiar(&d, Tipo::Carpeta, Duration::ZERO);
        assert_eq!((b, n, f), (175, 3, 0));
        assert!(d.exists(), "la carpeta raíz se conserva");
        assert!(!d.join("sub").exists(), "las subcarpetas vacías se borran");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn respeta_prefijo_y_edad() {
        let d = carpeta_prueba("prefijo");
        assert_eq!(medir(&d, Tipo::Prefijo("thumbcache_"), Duration::ZERO), (50, 1));
        // Archivos recién creados: con la edad mínima real no se tocan.
        assert_eq!(medir(&d, Tipo::Carpeta, EDAD_MINIMA), (0, 0));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn archivo_suelto() {
        let d = carpeta_prueba("archivo");
        let f = d.join("a.tmp");
        assert_eq!(medir(&f, Tipo::Archivo, Duration::ZERO), (100, 1));
        assert_eq!(medir(&d, Tipo::Archivo, Duration::ZERO), (0, 0), "una carpeta no cuenta como archivo");
        assert_eq!(limpiar(&f, Tipo::Archivo, Duration::ZERO), (100, 1, 0));
        assert!(!f.exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn zonas_sin_titulos_repetidos() {
        let z = zonas();
        let mut t: Vec<_> = z.iter().map(|z| z.titulo).collect();
        t.sort();
        t.dedup();
        assert_eq!(t.len(), z.len());
    }

    #[test]
    fn formatea_tamanos() {
        assert_eq!(tamano(512), "512 B");
        assert_eq!(tamano(1536), "1.5 KB");
        assert_eq!(tamano(3 * 1024 * 1024 * 1024), "3.0 GB");
    }
}
