//! Punto de restauración: se crea una vez por sesión, antes del primer cambio.

use crate::sistema::powershell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

pub const NOMBRE: &str = "Pre-Optimizacion-Pro";

/// Si el usuario quiere crear el punto antes del primer cambio (casilla de la interfaz).
pub static ACTIVADO: AtomicBool = AtomicBool::new(true);
/// Mutex: si varios ajustes empiezan a la vez, solo uno crea el punto y los demás esperan.
static CREADO: Mutex<bool> = Mutex::new(false);

/// Garantiza el punto antes de cambiar nada. Devuelve Some(mensaje) si lo acaba de crear.
pub fn asegurar() -> Result<Option<String>, String> {
    if !ACTIVADO.load(Ordering::Relaxed) {
        return Ok(None);
    }
    let mut creado = CREADO.lock().map_err(|_| "Error interno del punto de restauración".to_string())?;
    if *creado {
        return Ok(None);
    }
    let m = crear()?;
    *creado = true;
    Ok(Some(m))
}

pub fn ya_creado() -> bool {
    CREADO.lock().map(|c| *c).unwrap_or(false)
}

/// Crea un punto nuevo respetando la política y cadencia de restauración de Windows.
pub fn crear() -> Result<String, String> {
    if !crate::sistema::es_admin() {
        return Err("Para crear el punto de restauración, pulsa «Reabrir como admin» y confirma Windows.".into());
    }
    let script = format!(
        r#"$ErrorActionPreference='Stop'
$previo = Get-ComputerRestorePoint | Measure-Object -Property SequenceNumber -Maximum
$ultimo = [int]$previo.Maximum
Checkpoint-Computer -Description '{n}' -RestorePointType MODIFY_SETTINGS
$p = Get-ComputerRestorePoint | Where-Object {{ $_.Description -eq '{n}' -and $_.SequenceNumber -gt $ultimo }} |
     Sort-Object SequenceNumber -Descending | Select-Object -First 1
if ($p) {{ 'OK=' + $p.SequenceNumber }} else {{ 'FALLO=Windows no creó un punto nuevo. Revisa Protección del sistema y su límite de frecuencia.' }}"#,
        n = NOMBRE
    );
    let s = powershell(&script);
    if s.ok {
        if let Some(numero) = s.texto.lines()
            .find_map(|l| l.trim().strip_prefix("OK="))
            .and_then(|n| n.parse::<u32>().ok())
        {
            return Ok(format!("Punto de restauración '{NOMBRE}' creado (n.º {numero})."));
        }
    }
    let detalle = s.texto.lines().find(|linea| !linea.trim().is_empty())
        .map(|linea| linea.trim().strip_prefix("FALLO=").unwrap_or(linea.trim()))
        .unwrap_or("Windows no devolvió un punto nuevo.");
    let detalle: String = detalle.chars().take(280).collect();
    Err(format!("No se pudo crear el punto de restauración: {detalle}"))
}
