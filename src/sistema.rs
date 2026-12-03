//! Ejecución de comandos del sistema (PowerShell, powercfg, reg.exe) y utilidades.

use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct Salida {
    pub ok: bool,
    pub texto: String,
}

/// Ejecuta un programa sin abrir ventana de consola.
pub fn ejecutar(programa: &str, args: &[&str]) -> Salida {
    let mut cmd = Command::new(programa);
    cmd.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    match cmd.output() {
        Ok(o) => {
            let mut texto = String::from_utf8_lossy(&o.stdout).into_owned();
            let err = String::from_utf8_lossy(&o.stderr);
            if !err.trim().is_empty() {
                texto.push_str(&err);
            }
            Salida { ok: o.status.success(), texto }
        }
        Err(e) => Salida { ok: false, texto: format!("No se pudo ejecutar {programa}: {e}") },
    }
}

/// PowerShell sin perfil (evita los banners del perfil del usuario) y con salida UTF-8.
pub fn powershell(script: &str) -> Salida {
    let completo = format!("[Console]::OutputEncoding=[Text.Encoding]::UTF8; {script}");
    ejecutar("powershell", &["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", &completo])
}

pub fn es_admin() -> bool {
    let s = powershell(
        "([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent())\
         .IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)",
    );
    s.ok && s.texto.trim().eq_ignore_ascii_case("true")
}

/// Vuelve a abrir este mismo programa con permisos de administrador (aviso UAC).
pub fn reabrir_como_admin() -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    let ruta = exe.to_string_lossy().replace('\'', "''");
    powershell(&format!("Start-Process -FilePath '{ruta}' -Verb RunAs")).ok
}

pub fn parsear_pares(texto: &str) -> Vec<(String, String)> {
    texto
        .lines()
        .filter_map(|l| {
            let (k, v) = l.split_once('=')?;
            let k = k.trim();
            if k.is_empty() || k.contains(' ') {
                return None;
            }
            Some((k.to_string(), v.trim().to_string()))
        })
        .collect()
}

/// Diferencia horaria local en segundos, leída una vez de Windows.
pub fn desfase_horario() -> i64 {
    powershell("[int][TimeZoneInfo]::Local.GetUtcOffset([DateTime]::Now).TotalSeconds")
        .texto
        .trim()
        .parse()
        .unwrap_or(0)
}

/// Hora local "HH:MM:SS" a partir de la hora del sistema y el desfase.
pub fn hora(desfase: i64) -> String {
    let s = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    formatear_hora(s + desfase)
}

/// Fecha y hora locales «AAAA-MM-DD HH:MM» (algoritmo de días civiles de Howard Hinnant).
pub fn fecha_hora(desfase: i64) -> String {
    let s = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    formatear_fecha_hora(s + desfase)
}

pub fn formatear_fecha_hora(segundos: i64) -> String {
    let dias = segundos.div_euclid(86_400);
    let d = segundos.rem_euclid(86_400);
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dia = doy - (153 * mp + 2) / 5 + 1;
    let mes = if mp < 10 { mp + 3 } else { mp - 9 };
    let anio = yoe + era * 400 + i64::from(mes <= 2);
    format!("{anio:04}-{mes:02}-{dia:02} {:02}:{:02}", d / 3600, (d % 3600) / 60)
}

pub fn formatear_hora(segundos: i64) -> String {
    let d = segundos.rem_euclid(86_400);
    format!("{:02}:{:02}:{:02}", d / 3600, (d % 3600) / 60, d % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fecha_y_hora() {
        assert_eq!(formatear_fecha_hora(0), "1970-01-01 00:00");
        assert_eq!(formatear_fecha_hora(1_796_256_000 + 15 * 3600 + 30 * 60), "2026-12-03 15:30");
        assert_eq!(formatear_fecha_hora(951_782_400), "2000-02-29 00:00");
    }

    #[test]
    fn parsea_pares_ignora_ruido() {
        let p = parsear_pares("Linea de banner = no\nRAM=31.8\n=vacio\nGPU = RTX 3060\n");
        assert_eq!(p, vec![("RAM".into(), "31.8".into()), ("GPU".into(), "RTX 3060".into())]);
    }

    #[test]
    fn hora_local() {
        assert_eq!(formatear_hora(0), "00:00:00");
        assert_eq!(formatear_hora(86_400 + 3_661), "01:01:01");
        assert_eq!(formatear_hora(-60), "23:59:00");
    }
}
