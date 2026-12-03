//! Compresión transparente de carpetas (juegos y programas) con la herramienta oficial
//! `compact.exe /EXE` de Windows. Los archivos siguen funcionando igual: Windows los
//! descomprime al leerlos.
//!
//! Idea inspirada en CompactGUI (IridiumIO, GPL-3.0). Este código es propio: no copia
//! nada de CompactGUI, solo llama a la herramienta de Microsoft.

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Algoritmo {
    Xpress4k,
    Xpress8k,
    Xpress16k,
    Lzx,
}

impl Algoritmo {
    pub const TODOS: [Algoritmo; 4] = [Algoritmo::Xpress4k, Algoritmo::Xpress8k, Algoritmo::Xpress16k, Algoritmo::Lzx];

    pub fn nombre(self) -> &'static str {
        match self {
            Algoritmo::Xpress4k => "XPRESS 4K",
            Algoritmo::Xpress8k => "XPRESS 8K",
            Algoritmo::Xpress16k => "XPRESS 16K",
            Algoritmo::Lzx => "LZX",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            Algoritmo::Xpress4k => "El más rápido. Ahorra menos espacio.",
            Algoritmo::Xpress8k => "Equilibrio entre velocidad y ahorro. Recomendado para juegos.",
            Algoritmo::Xpress16k => "Más ahorro, comprime más despacio.",
            Algoritmo::Lzx => "El que más ahorra. Lento al comprimir; ideal para juegos que no se actualizan a menudo.",
        }
    }

    fn argumento(self) -> &'static str {
        match self {
            Algoritmo::Xpress4k => "/EXE:XPRESS4K",
            Algoritmo::Xpress8k => "/EXE:XPRESS8K",
            Algoritmo::Xpress16k => "/EXE:XPRESS16K",
            Algoritmo::Lzx => "/EXE:LZX",
        }
    }

    #[cfg(test)]
    pub fn por_nombre(s: &str) -> Option<Algoritmo> {
        Algoritmo::TODOS.into_iter().find(|a| a.nombre() == s)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Analisis {
    pub archivos: u64,
    /// Tamaño real de los datos.
    pub bytes: u64,
    /// Lo que ocupan en disco ahora.
    pub en_disco: u64,
    /// Archivos que ya ocupan menos de su tamaño real.
    pub comprimidos: u64,
}

impl Analisis {
    pub fn ahorro(&self) -> u64 {
        self.bytes.saturating_sub(self.en_disco)
    }
    pub fn porcentaje(&self) -> f32 {
        if self.bytes == 0 { 0.0 } else { self.ahorro() as f32 / self.bytes as f32 }
    }
}

/// Tamaño que ocupa un archivo en disco (tras la compresión).
#[cfg(windows)]
fn en_disco(ruta: &Path, tam: u64) -> u64 {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCompressedFileSizeW(nombre: *const u16, alto: *mut u32) -> u32;
    }
    let ancho: Vec<u16> = ruta.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    let mut alto: u32 = 0;
    let bajo = unsafe { GetCompressedFileSizeW(ancho.as_ptr(), &mut alto) };
    // 0xFFFFFFFF con alto 0 puede ser error: en ese caso se usa el tamaño normal.
    if bajo == u32::MAX && alto == 0 {
        return tam;
    }
    ((alto as u64) << 32) | bajo as u64
}

#[cfg(not(windows))]
fn en_disco(_ruta: &Path, tam: u64) -> u64 {
    tam
}

/// Recorre la carpeta (sin seguir enlaces) y mide tamaño real y en disco.
pub fn analizar(dir: &Path) -> Analisis {
    let mut a = Analisis::default();
    recorrer(dir, &mut a);
    a
}

fn recorrer(dir: &Path, a: &mut Analisis) {
    let Ok(entradas) = std::fs::read_dir(dir) else { return };
    for e in entradas.flatten() {
        let ruta = e.path();
        let Ok(meta) = std::fs::symlink_metadata(&ruta) else { continue };
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            recorrer(&ruta, a);
        } else {
            let tam = meta.len();
            let disco = en_disco(&ruta, tam);
            a.archivos += 1;
            a.bytes += tam;
            a.en_disco += disco;
            if disco < tam {
                a.comprimidos += 1;
            }
        }
    }
}

/// Comprueba que la carpeta se puede comprimir: existe, no es la raíz de una unidad
/// ni la carpeta de Windows (para eso Microsoft tiene CompactOS).
pub fn ruta_permitida(dir: &Path) -> Result<(), String> {
    if !dir.is_dir() {
        return Err("La carpeta no existe.".into());
    }
    if dir.parent().is_none() || dir.components().count() < 2 {
        return Err("No se comprime una unidad entera.".into());
    }
    let t = dir.to_string_lossy().to_lowercase().replace('/', "\\");
    let t = t.trim_end_matches('\\');
    if t.len() <= 3 {
        return Err("No se comprime una unidad entera.".into());
    }
    let win = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into()).to_lowercase();
    if t == win || t.starts_with(&format!("{win}\\")) {
        return Err("La carpeta de Windows no se toca.".into());
    }
    for prohibida in ["c:\\program files", "c:\\program files (x86)", "c:\\users", "c:\\programdata"] {
        if t == prohibida {
            return Err("Elige la carpeta de un programa o juego concreto, no la carpeta general.".into());
        }
    }
    Ok(())
}

/// Ejecuta compact.exe sobre la carpeta y sus subcarpetas.
/// `progreso` recibe cuántas líneas ha escrito compact (≈ archivos procesados).
fn compact(dir: &Path, args: &[&str], progreso: &mut dyn FnMut(u64)) -> Result<(), String> {
    let mut cmd = Command::new("compact");
    cmd.current_dir(dir).args(args).arg("*").stdout(Stdio::piped()).stderr(Stdio::null()).stdin(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let mut hijo = cmd.spawn().map_err(|e| format!("no se pudo iniciar compact: {e}"))?;
    if let Some(salida) = hijo.stdout.take() {
        let mut n = 0;
        // compact escribe en la página de códigos de la consola: solo se cuentan líneas.
        for l in BufReader::new(salida).split(b'\n').map_while(Result::ok) {
            if !l.iter().all(|b| b.is_ascii_whitespace()) {
                n += 1;
                if n % 50 == 0 {
                    progreso(n);
                }
            }
        }
    }
    hijo.wait().map_err(|e| e.to_string())?;
    Ok(())
}

/// Comprime con el algoritmo elegido. /I sigue aunque haya archivos en uso.
pub fn comprimir(dir: &Path, alg: Algoritmo, progreso: &mut dyn FnMut(u64)) -> Result<(), String> {
    ruta_permitida(dir)?;
    compact(dir, &["/C", "/S", "/A", "/I", alg.argumento()], progreso)
}

/// Deja la carpeta como estaba (quita la compresión /EXE).
pub fn descomprimir(dir: &Path, progreso: &mut dyn FnMut(u64)) -> Result<(), String> {
    if !dir.is_dir() {
        return Err("La carpeta no existe.".into());
    }
    compact(dir, &["/U", "/S", "/A", "/I", "/EXE"], progreso)
}

// ---------- Carpetas añadidas a mano (se guardan entre sesiones) ----------

fn ruta_lista() -> PathBuf {
    crate::motor::ruta_diario().with_file_name("carpetas-compresion.txt")
}

pub fn cargar_carpetas() -> Vec<PathBuf> {
    std::fs::read_to_string(ruta_lista())
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(PathBuf::from)
        .collect()
}

pub fn guardar_carpetas(c: &[PathBuf]) {
    let ruta = ruta_lista();
    if let Some(p) = ruta.parent() {
        let _ = std::fs::create_dir_all(p);
    }
    let texto: String = c.iter().map(|p| format!("{}\n", p.display())).collect();
    let _ = std::fs::write(ruta, texto);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn analiza_tamano_real() {
        let d = std::env::temp_dir().join(format!("titan-comp-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("sub")).unwrap();
        std::fs::write(d.join("a.bin"), vec![1u8; 300]).unwrap();
        std::fs::write(d.join("sub").join("b.bin"), vec![2u8; 200]).unwrap();
        let a = analizar(&d);
        assert_eq!(a.archivos, 2);
        assert_eq!(a.bytes, 500);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn rechaza_rutas_peligrosas() {
        assert!(ruta_permitida(Path::new("/")).is_err());
        assert!(ruta_permitida(Path::new("/no/existe/titan")).is_err());
        let d = std::env::temp_dir().join(format!("titan-comp-ok-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        assert!(ruta_permitida(&d).is_ok());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn porcentaje_y_nombres() {
        let a = Analisis { archivos: 1, bytes: 100, en_disco: 40, comprimidos: 1 };
        assert_eq!(a.ahorro(), 60);
        assert!((a.porcentaje() - 0.6).abs() < 1e-6);
        for alg in Algoritmo::TODOS {
            assert_eq!(Algoritmo::por_nombre(alg.nombre()), Some(alg));
        }
    }
}
