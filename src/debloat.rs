//! Apps preinstaladas que se pueden quitar. Solo para el usuario actual:
//! se pueden volver a instalar desde Microsoft Store.

use crate::sistema::powershell;
use std::collections::HashSet;

pub struct AppQuitable {
    pub titulo: &'static str,
    pub paquetes: &'static [&'static str],
}

pub static APPS: &[AppQuitable] = &[
    AppQuitable { titulo: "Copilot", paquetes: &["Microsoft.Copilot"] },
    AppQuitable { titulo: "Cortana", paquetes: &["Microsoft.549981C3F5F10"] },
    AppQuitable { titulo: "Noticias (Bing)", paquetes: &["Microsoft.BingNews"] },
    AppQuitable { titulo: "El Tiempo (Bing)", paquetes: &["Microsoft.BingWeather"] },
    AppQuitable { titulo: "Búsqueda de Bing", paquetes: &["Microsoft.BingSearch"] },
    AppQuitable { titulo: "Clipchamp", paquetes: &["Clipchamp.Clipchamp"] },
    AppQuitable { titulo: "Widgets", paquetes: &["MicrosoftWindows.Client.WebExperience"] },
    AppQuitable { titulo: "Obtener ayuda", paquetes: &["Microsoft.GetHelp"] },
    AppQuitable { titulo: "Consejos", paquetes: &["Microsoft.Getstarted"] },
    AppQuitable { titulo: "Solitaire Collection", paquetes: &["Microsoft.MicrosoftSolitaireCollection"] },
    AppQuitable { titulo: "Teams (personal)", paquetes: &["MicrosoftTeams", "MSTeams"] },
    AppQuitable { titulo: "Centro de opiniones", paquetes: &["Microsoft.WindowsFeedbackHub"] },
    AppQuitable { titulo: "Portal de realidad mixta", paquetes: &["Microsoft.MixedReality.Portal"] },
    AppQuitable { titulo: "Visor 3D", paquetes: &["Microsoft.Microsoft3DViewer"] },
    AppQuitable { titulo: "Paint 3D", paquetes: &["Microsoft.MSPaint"] },
    AppQuitable { titulo: "Contactos", paquetes: &["Microsoft.People"] },
    AppQuitable { titulo: "Correo y Calendario (antiguo)", paquetes: &["microsoft.windowscommunicationsapps"] },
    AppQuitable { titulo: "Asistencia rápida", paquetes: &["MicrosoftCorporationII.QuickAssist"] },
    AppQuitable { titulo: "Microsoft Family", paquetes: &["MicrosoftCorporationII.MicrosoftFamily"] },
    AppQuitable { titulo: "Power Automate", paquetes: &["Microsoft.PowerAutomateDesktop"] },
    AppQuitable { titulo: "Microsoft To Do", paquetes: &["Microsoft.Todos"] },
];

/// Nombres de paquete instalados para el usuario actual (en minúsculas).
pub fn instalados() -> HashSet<String> {
    powershell("Get-AppxPackage | ForEach-Object { $_.Name }")
        .texto
        .lines()
        .map(|l| l.trim().to_lowercase())
        .filter(|l| !l.is_empty())
        .collect()
}

pub fn esta_instalada(app: &AppQuitable, inst: &HashSet<String>) -> bool {
    app.paquetes.iter().any(|p| inst.contains(&p.to_lowercase()))
}

pub fn quitar(app: &AppQuitable) -> Result<(), String> {
    let mut errores = Vec::new();
    for p in app.paquetes {
        let s = powershell(&format!(
            "$p = Get-AppxPackage -Name '{p}'; if ($p) {{ $p | Remove-AppxPackage -ErrorAction Stop }}"
        ));
        if !s.ok {
            errores.push(s.texto.trim().to_string());
        }
    }
    if errores.is_empty() { Ok(()) } else { Err(errores.join(" | ")) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nunca_quita_apps_protegidas() {
        let protegidas = [
            "microsoft.windowsstore", "microsoft.xboxapp", "microsoft.gamingapp", "microsoft.gamingservices",
            "microsoft.xboxgamingoverlay", "microsoft.xboxidentityprovider", "microsoft.windows.photos",
            "microsoft.windowscalculator", "microsoft.windowsnotepad", "microsoft.windowsterminal",
            "microsoft.desktopappinstaller", "microsoft.paint", "microsoft.screensketch",
        ];
        for a in APPS {
            for p in a.paquetes {
                assert!(!protegidas.contains(&p.to_lowercase().as_str()), "{} está protegida", p);
            }
        }
    }

    #[test]
    fn detecta_instaladas_sin_mayusculas() {
        let inst: HashSet<String> = ["msteams".to_string()].into_iter().collect();
        let teams = APPS.iter().find(|a| a.titulo.starts_with("Teams")).unwrap();
        assert!(esta_instalada(teams, &inst));
    }
}
