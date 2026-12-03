//! Integración de la app con Windows: arranque al iniciar sesión, actualizaciones y donaciones.

use crate::sistema::powershell;

pub const REPO: &str = "pilahito/NexosOptimatus";
pub const KOFI: &str = "https://ko-fi.com/pilahito";
const TAREA: &str = "NexosOptimatus";

/// Comillas simples de PowerShell: se doblan las que haya dentro.
fn ps_texto(t: &str) -> String {
    format!("'{}'", t.replace('\'', "''"))
}

/// Abre una dirección web en el navegador predeterminado.
pub fn abrir_web(url: &str) {
    if url.starts_with("https://") {
        let url = url.to_string();
        std::thread::spawn(move || powershell(&format!("Start-Process {}", ps_texto(&url))));
    }
}

// ---------- Arranque con Windows ----------
// Tarea programada al iniciar sesión con privilegios altos: así abre como administrador sin aviso de UAC.

pub fn arranque_activo() -> bool {
    let s = powershell(&format!("if (Get-ScheduledTask -TaskName {} -ErrorAction SilentlyContinue) {{ 'SI' }}", ps_texto(TAREA)));
    s.texto.contains("SI")
}

pub fn activar_arranque(minimizado: bool) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let args = if minimizado { " -Argument '--minimizado'" } else { "" };
    let script = format!(
        "$a = New-ScheduledTaskAction -Execute {exe}{args}; \
         $t = New-ScheduledTaskTrigger -AtLogOn -User $env:USERNAME; \
         $p = New-ScheduledTaskPrincipal -UserId $env:USERNAME -LogonType Interactive -RunLevel Highest; \
         $s = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit 0; \
         Register-ScheduledTask -TaskName {tarea} -Action $a -Trigger $t -Principal $p -Settings $s -Force | Out-Null; 'OK'",
        exe = ps_texto(&exe.to_string_lossy()),
        tarea = ps_texto(TAREA),
    );
    let s = powershell(&script);
    if s.texto.contains("OK") { Ok(()) } else { Err(s.texto.trim().to_string()) }
}

pub fn desactivar_arranque() -> Result<(), String> {
    let s = powershell(&format!("Unregister-ScheduledTask -TaskName {} -Confirm:$false -ErrorAction Stop; 'OK'", ps_texto(TAREA)));
    if s.texto.contains("OK") { Ok(()) } else { Err(s.texto.trim().to_string()) }
}

// ---------- Actualizaciones ----------

#[derive(Clone, Debug, PartialEq)]
pub enum Actualizacion {
    AlDia(String),
    Nueva { version: String, url: String },
    SinPublicar,
    RepositorioNoDisponible,
    Error(String),
}

/// Consulta metadatos de Releases. No descarga, instala ni ejecuta archivos.
pub fn comprobar() -> Actualizacion {
    let script = format!(
        "try {{ \
            $r = Invoke-RestMethod -Uri 'https://api.github.com/repos/{REPO}/releases/latest' -Headers @{{'User-Agent'='NexosOptimatus'}} -TimeoutSec 10 -ErrorAction Stop; \
            if ($r.draft -or $r.prerelease) {{ 'NOREL' }} \
            else {{ 'TAG=' + $r.tag_name; 'URL=' + $r.html_url }} \
        }} catch {{ \
            if ($_.Exception.Response.StatusCode.value__ -eq 404) {{ \
                try {{ \
                    $repo = Invoke-RestMethod -Uri 'https://api.github.com/repos/{REPO}' -Headers @{{'User-Agent'='NexosOptimatus'}} -TimeoutSec 8 -ErrorAction Stop; \
                    if ($repo.full_name -ieq '{REPO}') {{ 'NOREL' }} else {{ 'NOREPO' }} \
                }} catch {{ \
                    if ($_.Exception.Response.StatusCode.value__ -eq 404) {{ 'NOREPO' }} \
                    else {{ 'ERR=' + $_.Exception.Message }} \
                }} \
            }} else {{ 'ERR=' + $_.Exception.Message }} \
        }}"
    );
    interpretar(&powershell(&script).texto, env!("CARGO_PKG_VERSION"))
}

pub fn interpretar(salida: &str, actual: &str) -> Actualizacion {
    if salida.lines().any(|l| l.trim() == "NOREPO") {
        return Actualizacion::RepositorioNoDisponible;
    }
    if salida.lines().any(|l| l.trim() == "NOREL") {
        return Actualizacion::SinPublicar;
    }
    let dato = |k: &str| {
        salida.lines().find_map(|l| l.trim().strip_prefix(k))
            .map(|v| v.trim().to_string())
    };
    if let Some(e) = dato("ERR=") {
        return Actualizacion::Error(e);
    }
    let (Some(tag), Some(url)) = (dato("TAG="), dato("URL=")) else {
        return Actualizacion::Error("Respuesta de GitHub no reconocida.".into());
    };
    let Some(remota) = partes_version(&tag) else {
        return Actualizacion::Error("Etiqueta de versión no válida.".into());
    };
    let Some(local) = partes_version(actual) else {
        return Actualizacion::Error("Versión instalada no válida.".into());
    };
    if url != format!("https://github.com/{REPO}/releases/tag/{tag}") {
        return Actualizacion::Error("GitHub devolvió un enlace ajeno a la publicación esperada.".into());
    }
    if remota > local {
        Actualizacion::Nueva { version: tag, url }
    } else {
        Actualizacion::AlDia(tag)
    }
}

/// Acepta etiquetas estables: 1 a 3 partes numéricas, opcionalmente precedidas por v.
fn partes_version(version: &str) -> Option<[u64; 3]> {
    let clean = version.trim();
    let clean = clean.strip_prefix(['v', 'V']).unwrap_or(clean);
    let mut out = [0; 3];
    for (i, parte) in clean.split('.').enumerate() {
        if i >= out.len() || parte.is_empty() || !parte.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        out[i] = parte.parse().ok()?;
    }
    Some(out)
}

pub fn es_mas_nueva(remota: &str, local: &str) -> bool {
    matches!((partes_version(remota), partes_version(local)), (Some(r), Some(l)) if r > l)
}

/// Abre el código de la etiqueta que el comprobador de actualizaciones acaba de verificar.
pub fn abrir_codigo_version(version: &str) -> Result<(), String> {
    let version = version.trim();
    if partes_version(version).is_none() {
        return Err("Etiqueta de código no válida.".into());
    }
    abrir_web(&format!("https://github.com/{REPO}/tree/{version}"));
    Ok(())
}

fn raiz_codigo_local() -> Option<std::path::PathBuf> {
    let exe = std::env::current_exe().ok();
    let build_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    exe.as_deref().and_then(std::path::Path::parent).into_iter()
        .flat_map(std::path::Path::ancestors)
        .chain(std::iter::once(build_root))
        .find(|path| {
            path.join("src/main.rs").is_file()
                && std::fs::read_to_string(path.join("Cargo.toml")).is_ok_and(|manifest| {
                    manifest.lines().any(|line| line.trim() == "name = \"nexos-optimatus\"")
                })
        })
        .and_then(|path| path.canonicalize().ok())
}

pub fn codigo_local_disponible() -> bool {
    raiz_codigo_local().is_some()
}

/// Abre la carpeta existente del proyecto, nunca sobrescribe o ejecuta el código.
pub fn abrir_codigo_local() -> Result<(), String> {
    let ruta = raiz_codigo_local().ok_or("No se encontró una copia local del código.")?;
    #[cfg(target_os = "windows")]
    {
        let windows = std::env::var_os("SystemRoot").ok_or("No se encontró la carpeta de Windows.")?;
        std::process::Command::new(std::path::PathBuf::from(windows).join("explorer.exe"))
            .arg(ruta).spawn().map(|_| ()).map_err(|e| e.to_string())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = ruta;
        Err("Abrir la carpeta local solo está disponible en Windows.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compara_versiones_estables() {
        assert!(es_mas_nueva("v0.4.0", "0.3.0"));
        assert!(es_mas_nueva("1.0", "0.9.9"));
        assert!(!es_mas_nueva("v0.3.0", "0.3.0"));
        assert!(!es_mas_nueva("0.2.9", "0.3.0"));
        assert!(!es_mas_nueva("0.4.0-rc.1", "0.3.0"));
        assert!(!es_mas_nueva("1.0.0.1", "0.3.0"));
    }

    #[test]
    fn distingue_repositorio_inaccesible_y_repositorio_sin_publicaciones() {
        assert_eq!(interpretar("NOREL", "0.3.0"), Actualizacion::SinPublicar);
        assert_eq!(interpretar("NOREPO", "0.3.0"), Actualizacion::RepositorioNoDisponible);
        assert!(matches!(interpretar("ERR=sin red", "0.3.0"), Actualizacion::Error(_)));
    }

    #[test]
    fn solo_enlaces_de_publicacion_del_mismo_repositorio_y_etiqueta() {
        let link = format!("https://github.com/{REPO}/releases/tag/v0.4.0");
        assert_eq!(
            interpretar(&format!("TAG=v0.4.0\nURL={link}"), "0.3.0"),
            Actualizacion::Nueva { version: "v0.4.0".into(), url: link }
        );
        let link = format!("https://github.com/{REPO}/releases/tag/v0.3.0");
        assert_eq!(
            interpretar(&format!("TAG=v0.3.0\nURL={link}"), "0.3.0"),
            Actualizacion::AlDia("v0.3.0".into())
        );
        for mal in [
            "https://github.com/x/y/releases/tag/v0.4.0".to_string(),
            format!("https://github.com/{REPO}/releases/tag/v0.4.0/download/app.exe"),
            format!("https://github.com/{REPO}/releases/tag/v0.4.1"),
        ] {
            assert!(matches!(interpretar(&format!("TAG=v0.4.0\nURL={mal}"), "0.3.0"), Actualizacion::Error(_)));
        }
        assert!(abrir_codigo_version("../main").is_err());
    }

    #[test]
    fn comillas_seguras() {
        assert_eq!(ps_texto("C:\\it's\\a.exe"), "'C:\\it''s\\a.exe'");
    }
}
