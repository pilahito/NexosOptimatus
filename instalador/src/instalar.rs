//! Lógica del instalador: qué se copia, dónde, accesos directos, entrada de «Agregar o quitar
//! programas» y desinstalación. Todo por usuario (HKCU y carpetas propias): no pide administrador.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const NOMBRE: &str = "NexosOptimatus";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const EDITOR: &str = "David (pilahito)";
pub const EXE: &str = "nexos-optimatus.exe";
pub const DESINSTALADOR: &str = "desinstalar.exe";
/// Lista de lo instalado, para que el desinstalador borre solo eso.
pub const MANIFIESTO: &str = "instalacion.txt";
const CLAVE_REGISTRO: &str = r"HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\NexosOptimatus";

/// El programa va dentro del instalador. Hay que compilar antes la app (crear-instalador.ps1 lo hace).
#[cfg(windows)]
const BIN_APP: &[u8] = include_bytes!("../../target/release/nexos-optimatus.exe");
#[cfg(not(windows))]
const BIN_APP: &[u8] = b"";

/// Archivos que se instalan: ruta relativa y contenido.
pub fn archivos() -> Vec<(&'static str, &'static [u8])> {
    vec![
        (EXE, BIN_APP),
        ("LICENSE.txt", include_bytes!("../../LICENSE")),
        ("README.md", include_bytes!("../../README.md")),
        (r"licencias\WinUtil-MIT.txt", include_bytes!("../../assets/licencias/WinUtil-MIT.txt")),
        (r"licencias\PresentMon-MIT.txt", include_bytes!("../../assets/licencias/PresentMon-MIT.txt")),
        (r"licencias\Inter-OFL.txt", include_bytes!("../../assets/fuentes/LICENCIA-Inter-OFL.txt")),
        (r"licencias\Phosphor-MIT.txt", include_bytes!("../../assets/fuentes/LICENCIA-Phosphor-MIT.txt")),
        (r"licencias\Vistas-previas-CC-BY-4.0.md", include_bytes!("../../assets/tienda/CREDITOS.md")),
    ]
}

#[derive(Clone, Debug)]
pub struct Opciones {
    pub carpeta: PathBuf,
    pub escritorio: bool,
    pub menu_inicio: bool,
}

/// Carpeta propuesta: G:\Programas si existe el disco G:, si no la carpeta de programas del usuario.
pub fn carpeta_por_defecto() -> PathBuf {
    if Path::new(r"G:\").is_dir() {
        PathBuf::from(r"G:\Programas\NexosOptimatus")
    } else {
        let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\NexosOptimatus"));
        base.join("Programs").join(NOMBRE)
    }
}

/// Comprueba la carpeta escrita por el usuario antes de tocar nada.
pub fn validar_carpeta(texto: &str) -> Result<PathBuf, String> {
    let t = texto.trim().trim_end_matches(['\\', '/']);
    if t.is_empty() {
        return Err("Escribe una carpeta.".into());
    }
    let b = t.as_bytes();
    let con_unidad = b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/');
    if !con_unidad {
        return Err("Usa una ruta completa, por ejemplo G:\\Programas\\NexosOptimatus.".into());
    }
    if t[3..].chars().any(|c| "<>\"|?*:".contains(c)) {
        return Err("La ruta tiene caracteres que Windows no admite.".into());
    }
    if t.len() <= 3 {
        return Err("No instales en la raíz de un disco: usa una subcarpeta.".into());
    }
    let baja = t.to_lowercase().replace('/', "\\");
    if baja[1..].starts_with(":\\windows") {
        return Err("No se puede instalar dentro de Windows.".into());
    }
    Ok(PathBuf::from(t.replace('/', "\\")))
}

/// Texto literal para PowerShell entre comillas simples (las comillas se duplican, también las tipográficas).
pub fn literal_ps(s: &str) -> String {
    let mut out = String::from("'");
    for c in s.chars() {
        if matches!(c, '\'' | '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}') {
            out.push(c);
        }
        out.push(c);
    }
    out.push('\'');
    out
}

fn powershell(script: &str) -> Result<String, String> {
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let o = cmd.output().map_err(|e| format!("No se pudo abrir PowerShell: {e}"))?;
    let salida = String::from_utf8_lossy(&o.stdout).to_string();
    if o.status.success() {
        Ok(salida)
    } else {
        Err(format!("PowerShell: {}", String::from_utf8_lossy(&o.stderr).trim()))
    }
}

/// ¿Está abierto NexosOptimatus? Si lo está, no se puede sustituir el .exe.
pub fn app_abierta() -> bool {
    let mut cmd = Command::new("tasklist");
    cmd.args(["/FI", &format!("IMAGENAME eq {EXE}"), "/NH"]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).to_lowercase().contains(EXE)).unwrap_or(false)
}

/// Valores de la entrada en «Agregar o quitar programas».
pub fn valores_registro(carpeta: &Path, tam_kb: u64) -> Vec<(&'static str, String)> {
    // Con «\\» a mano: el resultado es una ruta de Windows aunque las pruebas corran en otro sistema.
    let base = carpeta.display().to_string();
    let exe = format!("{base}\\{EXE}");
    let des = format!("{base}\\{DESINSTALADOR}");
    vec![
        ("DisplayName", NOMBRE.to_string()),
        ("DisplayVersion", VERSION.to_string()),
        ("Publisher", EDITOR.to_string()),
        ("DisplayIcon", exe),
        ("InstallLocation", base),
        ("UninstallString", format!("\"{des}\" --desinstalar")),
        ("URLInfoAbout", "https://github.com/pilahito/NexosOptimatus".to_string()),
        ("EstimatedSize", tam_kb.to_string()),
    ]
}

fn script_registro(carpeta: &Path, tam_kb: u64) -> String {
    let mut s = format!("$k={}\nNew-Item -Path $k -Force | Out-Null\n", literal_ps(CLAVE_REGISTRO));
    for (n, v) in valores_registro(carpeta, tam_kb) {
        if n == "EstimatedSize" {
            s += &format!("New-ItemProperty -Path $k -Name 'EstimatedSize' -Value {v} -PropertyType DWord -Force | Out-Null\n");
        } else {
            s += &format!("New-ItemProperty -Path $k -Name {} -Value {} -PropertyType String -Force | Out-Null\n", literal_ps(n), literal_ps(&v));
        }
    }
    s += "New-ItemProperty -Path $k -Name 'NoModify' -Value 1 -PropertyType DWord -Force | Out-Null\n";
    s += "New-ItemProperty -Path $k -Name 'NoRepair' -Value 1 -PropertyType DWord -Force | Out-Null\n";
    s
}

fn script_accesos(exe: &Path, carpeta: &Path, opciones: &Opciones) -> String {
    let mut donde = Vec::new();
    if opciones.escritorio {
        donde.push("'Desktop'");
    }
    if opciones.menu_inicio {
        donde.push("'Programs'");
    }
    format!(
        "$w = New-Object -ComObject WScript.Shell\n\
         foreach ($d in @({})) {{\n\
           $lnk = Join-Path ([Environment]::GetFolderPath($d)) 'NexosOptimatus.lnk'\n\
           $s = $w.CreateShortcut($lnk); $s.TargetPath = {exe}; $s.WorkingDirectory = {dir}\n\
           $s.IconLocation = {exe} + ',0'; $s.Description = 'Optimizador de Windows 11'; $s.Save(); $lnk\n\
         }}\n",
        donde.join(","),
        exe = literal_ps(&exe.display().to_string()),
        dir = literal_ps(&carpeta.display().to_string()),
    )
}

/// Instala. `avance(fracción, texto)` informa del paso actual. Devuelve un resumen.
pub fn instalar(opciones: &Opciones, avance: &dyn Fn(f32, &str)) -> Result<String, String> {
    let dir = &opciones.carpeta;
    if app_abierta() {
        return Err("NexosOptimatus está abierto. Ciérralo y vuelve a pulsar Instalar.".into());
    }
    avance(0.05, "Creando la carpeta…");
    fs::create_dir_all(dir.join("licencias")).map_err(|e| format!("No se pudo crear {}: {e}", dir.display()))?;

    let lista = archivos();
    let mut manifiesto = Vec::new();
    let mut bytes: u64 = 0;
    for (i, (rel, datos)) in lista.iter().enumerate() {
        avance(0.1 + 0.55 * i as f32 / lista.len() as f32, &format!("Copiando {rel}…"));
        if datos.is_empty() {
            return Err(format!("Este instalador no lleva {rel}: vuelve a crearlo con crear-instalador.ps1."));
        }
        fs::write(dir.join(rel), datos).map_err(|e| format!("No se pudo escribir {rel}: {e}"))?;
        bytes += datos.len() as u64;
        manifiesto.push(format!("archivo={rel}"));
    }

    avance(0.7, "Copiando el desinstalador…");
    let propio = std::env::current_exe().map_err(|e| e.to_string())?;
    let destino = dir.join(DESINSTALADOR);
    if propio != destino {
        bytes += fs::copy(&propio, &destino).map_err(|e| format!("No se pudo copiar el desinstalador: {e}"))?;
    }

    let exe = dir.join(EXE);
    if opciones.escritorio || opciones.menu_inicio {
        avance(0.8, "Creando accesos directos…");
        let salida = powershell(&script_accesos(&exe, dir, opciones))?;
        manifiesto.extend(salida.lines().map(str::trim).filter(|l| l.ends_with(".lnk")).map(|l| format!("acceso={l}")));
    }

    avance(0.9, "Registrando en «Agregar o quitar programas»…");
    powershell(&script_registro(dir, bytes / 1024))?;
    fs::write(dir.join(MANIFIESTO), manifiesto.join("\r\n") + "\r\n").map_err(|e| e.to_string())?;

    avance(1.0, "Listo");
    Ok(format!("Instalado en {}", dir.display()))
}

/// Qué borrar según el manifiesto: (archivos relativos, accesos directos).
pub fn leer_manifiesto(texto: &str) -> (Vec<String>, Vec<String>) {
    let mut archivos = Vec::new();
    let mut accesos = Vec::new();
    for l in texto.lines() {
        match l.trim().split_once('=') {
            Some(("archivo", v)) if !v.contains("..") => archivos.push(v.to_string()),
            Some(("acceso", v)) if v.to_lowercase().ends_with(".lnk") => accesos.push(v.to_string()),
            _ => {}
        }
    }
    (archivos, accesos)
}

/// Carpeta donde está el desinstalador que se está ejecutando.
pub fn carpeta_actual() -> Option<PathBuf> {
    std::env::current_exe().ok()?.parent().map(Path::to_path_buf)
}

/// Desinstala lo que dice el manifiesto. Los ajustes y el registro de cambios (en %LOCALAPPDATA%)
/// se conservan salvo que se pida lo contrario: sirven para deshacer cambios más tarde.
pub fn desinstalar(dir: &Path, borrar_datos: bool, avance: &dyn Fn(f32, &str)) -> Result<String, String> {
    if app_abierta() {
        return Err("NexosOptimatus está abierto. Ciérralo y vuelve a pulsar Desinstalar.".into());
    }
    let texto = fs::read_to_string(dir.join(MANIFIESTO)).map_err(|_| format!("No encuentro {MANIFIESTO} en {}.", dir.display()))?;
    let (archivos, accesos) = leer_manifiesto(&texto);
    avance(0.2, "Quitando accesos directos…");
    for a in &accesos {
        let _ = fs::remove_file(a);
    }
    avance(0.4, "Borrando archivos…");
    for a in &archivos {
        let _ = fs::remove_file(dir.join(a));
    }
    let _ = fs::remove_dir(dir.join("licencias"));
    let _ = fs::remove_file(dir.join(MANIFIESTO));
    avance(0.7, "Quitando la entrada de «Agregar o quitar programas»…");
    powershell(&format!("Remove-Item -Path {} -Recurse -Force -ErrorAction SilentlyContinue", literal_ps(CLAVE_REGISTRO)))?;
    if borrar_datos {
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            let _ = fs::remove_dir_all(PathBuf::from(local).join("TitanOptimizer"));
        }
    }
    avance(1.0, "Listo");
    Ok(format!("{NOMBRE} se ha desinstalado."))
}

/// El desinstalador no puede borrarse a sí mismo mientras corre: lo hace cmd unos segundos después.
/// `rmdir` sin /s solo quita la carpeta si quedó vacía (nunca borra archivos ajenos).
pub fn borrarse_al_salir(dir: &Path) {
    let des = dir.join(DESINSTALADOR);
    let orden = format!("ping -n 3 127.0.0.1 >nul & del /f /q \"{}\" & rmdir \"{}\"", des.display(), dir.display());
    let mut cmd = Command::new("cmd");
    cmd.args(["/C", &orden]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000 | 0x0000_0008); // sin ventana, separado
    }
    let _ = cmd.spawn();
}

/// Abre el programa ya instalado.
pub fn abrir(dir: &Path) {
    let _ = Command::new(dir.join(EXE)).current_dir(dir).spawn();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valida_carpetas() {
        assert_eq!(validar_carpeta(r"G:\Programas\NexosOptimatus\").unwrap(), PathBuf::from(r"G:\Programas\NexosOptimatus"));
        assert_eq!(validar_carpeta("g:/Apps/Nexos").unwrap(), PathBuf::from(r"g:\Apps\Nexos"));
        assert!(validar_carpeta("").is_err());
        assert!(validar_carpeta(r"G:\").is_err());
        assert!(validar_carpeta(r"Programas\Nexos").is_err());
        assert!(validar_carpeta(r"G:\a|b").is_err());
        assert!(validar_carpeta(r"C:\Windows\System32\Nexos").is_err());
    }

    #[test]
    fn literales_de_powershell_seguros() {
        assert_eq!(literal_ps(r"G:\Mis cosas"), r"'G:\Mis cosas'");
        assert_eq!(literal_ps("G:\\D'Artagnan"), "'G:\\D''Artagnan'");
        assert_eq!(literal_ps("a\u{2019}b"), "'a\u{2019}\u{2019}b'");
    }

    #[test]
    fn registro_y_manifiesto() {
        let v = valores_registro(Path::new(r"G:\Programas\NexosOptimatus"), 9000);
        let busca = |n: &str| v.iter().find(|(k, _)| *k == n).map(|(_, x)| x.clone()).unwrap();
        assert_eq!(busca("UninstallString"), r#""G:\Programas\NexosOptimatus\desinstalar.exe" --desinstalar"#);
        assert_eq!(busca("DisplayIcon"), r"G:\Programas\NexosOptimatus\nexos-optimatus.exe");
        assert_eq!(busca("DisplayVersion"), VERSION);

        let (a, l) = leer_manifiesto("archivo=nexos-optimatus.exe\r\narchivo=..\\..\\x\r\nacceso=C:\\U\\Desktop\\NexosOptimatus.lnk\r\nacceso=C:\\malo.exe\r\nbasura\r\n");
        assert_eq!(a, vec!["nexos-optimatus.exe"]);
        assert_eq!(l, vec![r"C:\U\Desktop\NexosOptimatus.lnk"]);
    }

    #[test]
    fn script_de_accesos_solo_los_elegidos() {
        let o = Opciones { carpeta: PathBuf::from(r"G:\P\N"), escritorio: true, menu_inicio: false };
        let s = script_accesos(Path::new(r"G:\P\N\nexos-optimatus.exe"), &o.carpeta, &o);
        assert!(s.contains("@('Desktop')"));
        assert!(!s.contains("Programs"));
    }
}
