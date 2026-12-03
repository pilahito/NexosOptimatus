//! Fase 2: diagnóstico de solo lectura. No cambia nada del sistema.

use crate::sistema::{parsear_pares, powershell};

#[derive(Debug, Default, Clone)]
pub struct Proceso {
    pub nombre: String,
    pub mb: u64,
}

#[derive(Debug, Default, Clone)]
pub struct Diagnostico {
    pub admin: bool,
    pub so: String,
    pub cpu: String,
    pub gpu: String,
    pub ram_total_gb: f64,
    pub ram_libre_gb: f64,
    pub plan_energia: String,
    pub modo_juego: String,
    pub discos: Vec<String>,
    pub juegos: Vec<String>,
    pub procesos: Vec<Proceso>,
}

impl Diagnostico {
    pub fn ram_uso_pct(&self) -> u32 {
        if self.ram_total_gb <= 0.0 {
            return 0;
        }
        (((self.ram_total_gb - self.ram_libre_gb) / self.ram_total_gb) * 100.0).round() as u32
    }
}

/// Script de lectura. Cada dato sale como CLAVE=valor para no depender de JSON.
const SCRIPT: &str = r#"
$ErrorActionPreference='SilentlyContinue'
$os=Get-CimInstance Win32_OperatingSystem
$cv=Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'
"SO=Windows 11 " + $cv.EditionID + " " + $cv.DisplayVersion + " (build " + $cv.CurrentBuild + ")"
"CPU=" + (Get-CimInstance Win32_Processor | Select-Object -First 1).Name
"GPU=" + ((Get-CimInstance Win32_VideoController | ForEach-Object { $_.Name }) -join ', ')
"RAMTOTAL=" + [math]::Round($os.TotalVisibleMemorySize/1MB,2)
"RAMLIBRE=" + [math]::Round($os.FreePhysicalMemory/1MB,2)
"PLAN=" + ((powercfg /getactivescheme) -join ' ').Trim()
"MODOJUEGO=" + (Get-ItemProperty 'HKCU:\Software\Microsoft\GameBar' -Name AutoGameModeEnabled).AutoGameModeEnabled
Get-PhysicalDisk | ForEach-Object { "DISCO=" + $_.FriendlyName + " | " + $_.MediaType + " | " + [math]::Round($_.Size/1GB) + " GB" }
$pat='Fortnite|Minecraft|Rainbow|Steam|Epic Games'
Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*','HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*' | Where-Object { $_.DisplayName -match $pat } | ForEach-Object { "JUEGO=" + $_.DisplayName }
foreach ($r in @('G:\PrismLauncher\instances',"$env:APPDATA\PrismLauncher\instances")) { if (Test-Path $r) { Get-ChildItem $r -Directory | ForEach-Object { "JUEGO=Minecraft (Prism): " + $_.Name } } }
Get-Process | Group-Object ProcessName | ForEach-Object { [pscustomobject]@{N=$_.Name;M=[math]::Round((($_.Group|Measure-Object WorkingSet64 -Sum).Sum)/1MB)} } | Sort-Object M -Descending | Select-Object -First 12 | ForEach-Object { "PROC=" + $_.N + "|" + $_.M }
"#;

pub fn recoger(admin: bool) -> Diagnostico {
    let salida = powershell(SCRIPT);
    let mut d = interpretar(&salida.texto);
    d.admin = admin;
    d
}

/// Convierte la salida del script en el diagnóstico. Separado para poder probarlo.
pub fn interpretar(texto: &str) -> Diagnostico {
    let mut d = Diagnostico::default();
    for (k, v) in parsear_pares(texto) {
        match k.as_str() {
            "SO" => d.so = v,
            "CPU" => d.cpu = v,
            "GPU" => d.gpu = v,
            "RAMTOTAL" => d.ram_total_gb = num(&v),
            "RAMLIBRE" => d.ram_libre_gb = num(&v),
            "PLAN" => d.plan_energia = v,
            "MODOJUEGO" => {
                d.modo_juego = match v.as_str() {
                    "1" => "Activado".into(),
                    "0" => "Desactivado".into(),
                    _ => "Por defecto (activado)".into(),
                }
            }
            "DISCO" => d.discos.push(v),
            "JUEGO" => {
                if !d.juegos.contains(&v) {
                    d.juegos.push(v)
                }
            }
            "PROC" => {
                if let Some((n, m)) = v.rsplit_once('|') {
                    d.procesos.push(Proceso { nombre: n.to_string(), mb: m.trim().parse().unwrap_or(0) });
                }
            }
            _ => {}
        }
    }
    d
}

/// PowerShell en español puede usar coma decimal.
fn num(v: &str) -> f64 {
    v.replace(',', ".").parse().unwrap_or(0.0)
}

// ---------- Sugerencias de 1 clic ----------

/// Qué hace el botón de una sugerencia.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccionSugerida {
    /// Activar un ajuste del catálogo (se aplica al momento, con punto de restauración).
    Ajuste(&'static str),
    PresetSeguro,
    Limpieza,
    LiberarRam,
    Admin,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sugerencia {
    pub titulo: &'static str,
    pub desc: String,
    pub boton: &'static str,
    pub accion: AccionSugerida,
}

/// Datos que necesitan las sugerencias. `None` = aún no se sabe (no se sugiere nada).
#[derive(Clone, Copy, Debug, Default)]
pub struct Datos {
    pub admin: Option<bool>,
    pub modo_juego: Option<bool>,
    pub plan_alto: Option<bool>,
    pub ram_pct: Option<f32>,
    pub disco_libre_pct: Option<f32>,
    /// Ajustes de privacidad del preset Seguro que aún no están puestos.
    pub privacidad_pendiente: usize,
}

pub fn sugerencias(d: &Datos) -> Vec<Sugerencia> {
    let mut v = Vec::new();
    if d.admin == Some(false) {
        v.push(Sugerencia {
            titulo: "Sin permisos de administrador",
            desc: "Los ajustes del equipo y los servicios fallarán hasta que reabras la app como administrador.".into(),
            boton: "Reabrir como admin",
            accion: AccionSugerida::Admin,
        });
    }
    if d.modo_juego == Some(false) {
        v.push(Sugerencia {
            titulo: "Modo juego desactivado",
            desc: "Windows no da prioridad a los juegos ni frena las tareas de fondo mientras juegas.".into(),
            boton: "Activar",
            accion: AccionSugerida::Ajuste("modo-juego"),
        });
    }
    if d.plan_alto == Some(false) {
        v.push(Sugerencia {
            titulo: "Plan de energía equilibrado",
            desc: "El plan de alto rendimiento evita que la CPU baje de frecuencia en mitad de una partida.".into(),
            boton: "Usar alto rendimiento",
            accion: AccionSugerida::Ajuste("plan-alto"),
        });
    }
    if d.ram_pct.is_some_and(|p| p >= 85.0) {
        v.push(Sugerencia {
            titulo: "RAM casi llena",
            desc: format!("Hay un {:.0} % en uso. Liberar la memoria en espera puede quitar tirones.", d.ram_pct.unwrap_or(0.0)),
            boton: "Liberar RAM",
            accion: AccionSugerida::LiberarRam,
        });
    }
    if d.disco_libre_pct.is_some_and(|p| p < 15.0) {
        v.push(Sugerencia {
            titulo: "Poco espacio en C:",
            desc: format!("Solo queda un {:.0} % libre. Windows va más lento con el disco del sistema lleno.", d.disco_libre_pct.unwrap_or(0.0)),
            boton: "Ir a Limpieza",
            accion: AccionSugerida::Limpieza,
        });
    }
    if d.privacidad_pendiente >= 5 {
        v.push(Sugerencia {
            titulo: "Telemetría y anuncios activos",
            desc: format!("{} ajustes de privacidad del perfil L1 siguen sin poner.", d.privacidad_pendiente),
            boton: "Aplicar L1 · Blindaje de privacidad",
            accion: AccionSugerida::PresetSeguro,
        });
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interpreta_salida_real() {
        let t = "SO=Windows 11 Professional 25H2 (build 26200)\nRAMTOTAL=31,84\nRAMLIBRE=2,4\n\
                 MODOJUEGO=\nDISCO=Samsung | SSD | 1863 GB\nJUEGO=Fortnite\nJUEGO=Fortnite\n\
                 PROC=brave|5154\nPROC=claude|2173\n";
        let d = interpretar(t);
        assert_eq!(d.ram_total_gb, 31.84);
        assert_eq!(d.ram_uso_pct(), 92);
        assert_eq!(d.modo_juego, "Por defecto (activado)");
        assert_eq!(d.juegos.len(), 1);
        assert_eq!(d.procesos[0].nombre, "brave");
        assert_eq!(d.procesos[1].mb, 2173);
    }

    #[test]
    fn sugerencias_solo_con_datos() {
        assert!(sugerencias(&Datos::default()).is_empty(), "sin datos no se sugiere nada");
        let d = Datos {
            admin: Some(true),
            modo_juego: Some(false),
            plan_alto: Some(false),
            ram_pct: Some(90.0),
            disco_libre_pct: Some(50.0),
            privacidad_pendiente: 2,
        };
        let s = sugerencias(&d);
        let acciones: Vec<AccionSugerida> = s.iter().map(|x| x.accion).collect();
        assert_eq!(acciones, vec![AccionSugerida::Ajuste("modo-juego"), AccionSugerida::Ajuste("plan-alto"), AccionSugerida::LiberarRam]);
    }

    #[test]
    fn las_sugerencias_apuntan_a_ajustes_reales() {
        let d = Datos { modo_juego: Some(false), plan_alto: Some(false), ..Default::default() };
        for s in sugerencias(&d) {
            if let AccionSugerida::Ajuste(id) = s.accion {
                assert!(crate::catalogo::buscar(id).is_some(), "{id} no está en el catálogo");
            }
        }
    }
}
