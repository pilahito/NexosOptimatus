//! Catálogo de ajustes. Solo claves y servicios documentados de Windows.
//! Ninguno toca Defender, Windows Update, Xbox/Gaming Services, Office, WSL ni la red Ethernet.

use crate::motor::{Cambio, PLAN_ALTO};
use Cambio::{Clave, Dword, Hibernacion, Plan, Powercfg, Servicio, Texto};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Categoria {
    Privacidad,
    Rendimiento,
    Gaming,
    Servicios,
    Interfaz,
    Red,
    Permisos,
    /// Políticas de Edge, Brave y Firefox. Se muestran en Debloat, no en el menú Sistema.
    Navegadores,
}

impl Categoria {
    /// Categorías con entrada propia en el menú lateral.
    pub const MENU: [Categoria; 7] = [
        Categoria::Privacidad,
        Categoria::Rendimiento,
        Categoria::Gaming,
        Categoria::Servicios,
        Categoria::Interfaz,
        Categoria::Red,
        Categoria::Permisos,
    ];
    #[cfg(test)]
    pub const TODAS: [Categoria; 8] = [
        Categoria::Privacidad,
        Categoria::Rendimiento,
        Categoria::Gaming,
        Categoria::Servicios,
        Categoria::Interfaz,
        Categoria::Red,
        Categoria::Permisos,
        Categoria::Navegadores,
    ];
    pub fn nombre(self) -> &'static str {
        match self {
            Categoria::Privacidad => "Privacidad",
            Categoria::Rendimiento => "Rendimiento",
            Categoria::Gaming => "Gaming",
            Categoria::Servicios => "Servicios",
            Categoria::Interfaz => "Interfaz",
            Categoria::Red => "Red",
            Categoria::Permisos => "Permisos",
            Categoria::Navegadores => "Navegadores",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Preset {
    /// Fuera de los modos: solo a mano.
    Ninguno,
    Seguro,
    Equilibrado,
    Rendimiento,
    Gaming,
}

impl Preset {
    /// Modos que se pueden aplicar, de menos a más. Cada uno incluye los anteriores.
    pub const MODOS: [Preset; 4] = [Preset::Seguro, Preset::Equilibrado, Preset::Rendimiento, Preset::Gaming];
}

pub struct Ajuste {
    pub id: &'static str,
    pub cat: Categoria,
    pub titulo: &'static str,
    pub desc: &'static str,
    /// Aviso de efecto secundario, si lo hay.
    pub aviso: Option<&'static str>,
    pub preset: Preset,
    pub cambios: &'static [Cambio],
}

/// Navegadores con políticas en Debloat. Todas en HKLM\SOFTWARE\Policies (documentación oficial de cada uno).
pub const NAVEGADORES: [(&str, &str); 3] = [
    ("Edge", r"HKLM\SOFTWARE\Policies\Microsoft\Edge"),
    ("Brave", r"HKLM\SOFTWARE\Policies\BraveSoftware\Brave"),
    ("Firefox", r"HKLM\SOFTWARE\Policies\Mozilla\Firefox"),
];
const EDGE: &str = NAVEGADORES[0].1;
const BRAVE: &str = NAVEGADORES[1].1;
const FIREFOX: &str = NAVEGADORES[2].1;
const AVISO_GESTIONADO: Option<&str> = Some("El navegador mostrará «Administrado por tu organización» mientras esté puesto.");

/// A qué navegador pertenece un ajuste de la categoría Navegadores.
pub fn navegador(a: &Ajuste) -> Option<&'static str> {
    let clave = match a.cambios.first()? {
        Cambio::Dword { clave, .. } => *clave,
        _ => return None,
    };
    NAVEGADORES.iter().find(|(_, c)| *c == clave).map(|(n, _)| *n)
}

macro_rules! politica {
    ($id:expr, $clave:expr, $nombre:expr, $valor:expr, $titulo:expr, $desc:expr) => {
        Ajuste {
            id: $id,
            cat: Categoria::Navegadores,
            titulo: $titulo,
            desc: $desc,
            aviso: AVISO_GESTIONADO,
            preset: Preset::Ninguno,
            cambios: &[Dword { clave: $clave, nombre: $nombre, valor: $valor, def: None }],
        }
    };
}

const CDM: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager";
const ADV: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
const TEMA: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const MULTI: &str = r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile";

macro_rules! servicio {
    ($id:expr, $nombre:expr, $titulo:expr, $desc:expr, $def:expr, $aviso:expr) => {
        Ajuste {
            id: $id,
            cat: Categoria::Servicios,
            titulo: $titulo,
            desc: $desc,
            aviso: $aviso,
            preset: Preset::Ninguno,
            cambios: &[Servicio { nombre: $nombre, inicio: "Disabled", def: $def }],
        }
    };
}

/// Interruptor general de Windows para un permiso de apps (Configuración > Privacidad),
/// en HKLM\...\CapabilityAccessManager\ConsentStore\<permiso>, valor "Value" = Allow/Deny.
/// Clave del equipo: afecta a todas las cuentas. Activar el ajuste = BLOQUEAR el permiso.
macro_rules! permiso {
    ($id:expr, $cap:expr, $titulo:expr, $desc:expr, $aviso:expr) => {
        Ajuste {
            id: $id,
            cat: Categoria::Permisos,
            titulo: $titulo,
            desc: $desc,
            aviso: $aviso,
            preset: Preset::Ninguno,
            cambios: &[Texto { clave: concat!(r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\", $cap), nombre: "Value", valor: "Deny", def: Some("Allow") }],
        }
    };
}

pub static AJUSTES: &[Ajuste] = &[
    // ---------------- Privacidad ----------------
    Ajuste { id: "publicidad", cat: Categoria::Privacidad, titulo: "Desactivar ID de publicidad",
        desc: "Las apps dejan de usar un identificador para mostrarte anuncios personalizados.",
        aviso: None, preset: Preset::Seguro,
        cambios: &[Dword { clave: r"HKCU\Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo", nombre: "Enabled", valor: 0, def: Some(1) }] },
    Ajuste { id: "telemetria-politica", cat: Categoria::Privacidad, titulo: "Telemetría al mínimo",
        desc: "Directiva AllowTelemetry = 0. En Windows Pro se aplica el mínimo permitido.",
        aviso: None, preset: Preset::Seguro,
        cambios: &[Dword { clave: r"HKLM\SOFTWARE\Policies\Microsoft\Windows\DataCollection", nombre: "AllowTelemetry", valor: 0, def: None }] },
    Ajuste { id: "telemetria-servicio", cat: Categoria::Privacidad, titulo: "Servicio de telemetría (DiagTrack)",
        desc: "Desactiva el servicio que envía datos de diagnóstico a Microsoft.",
        aviso: None, preset: Preset::Seguro,
        cambios: &[Servicio { nombre: "DiagTrack", inicio: "Disabled", def: "Automatic" }] },
    Ajuste { id: "experiencias", cat: Categoria::Privacidad, titulo: "Sin experiencias personalizadas",
        desc: "Microsoft no usa tus datos de diagnóstico para consejos y ofertas.",
        aviso: None, preset: Preset::Seguro,
        cambios: &[Dword { clave: r"HKCU\Software\Microsoft\Windows\CurrentVersion\Privacy", nombre: "TailoredExperiencesWithDiagnosticDataEnabled", valor: 0, def: None }] },
    Ajuste { id: "historial", cat: Categoria::Privacidad, titulo: "Sin historial de actividad",
        desc: "Windows deja de publicar las apps y archivos que usas.",
        aviso: None, preset: Preset::Seguro,
        cambios: &[Dword { clave: r"HKLM\SOFTWARE\Policies\Microsoft\Windows\System", nombre: "PublishUserActivities", valor: 0, def: None }] },
    Ajuste { id: "sugerencias-inicio", cat: Categoria::Privacidad, titulo: "Sin sugerencias en Inicio",
        desc: "Quita las apps recomendadas y promociones del menú Inicio.",
        aviso: None, preset: Preset::Seguro,
        cambios: &[
            Dword { clave: CDM, nombre: "SubscribedContent-338388Enabled", valor: 0, def: Some(1) },
            Dword { clave: CDM, nombre: "SystemPaneSuggestionsEnabled", valor: 0, def: Some(1) },
        ] },
    Ajuste { id: "consejos", cat: Categoria::Privacidad, titulo: "Sin consejos y trucos",
        desc: "Desactiva las notificaciones de consejos sobre Windows.",
        aviso: None, preset: Preset::Seguro,
        cambios: &[Dword { clave: CDM, nombre: "SubscribedContent-338389Enabled", valor: 0, def: Some(1) }] },
    Ajuste { id: "apps-silenciosas", cat: Categoria::Privacidad, titulo: "Sin instalación silenciosa de apps",
        desc: "Impide que Windows instale apps sugeridas sin preguntarte.",
        aviso: None, preset: Preset::Seguro,
        cambios: &[Dword { clave: CDM, nombre: "SilentInstalledAppsEnabled", valor: 0, def: Some(1) }] },
    Ajuste { id: "pantalla-bloqueo", cat: Categoria::Privacidad, titulo: "Pantalla de bloqueo sin anuncios",
        desc: "Quita datos curiosos, consejos y promociones de la pantalla de bloqueo.",
        aviso: None, preset: Preset::Seguro,
        cambios: &[
            Dword { clave: CDM, nombre: "RotatingLockScreenOverlayEnabled", valor: 0, def: Some(1) },
            Dword { clave: CDM, nombre: "SubscribedContent-338387Enabled", valor: 0, def: Some(1) },
        ] },
    Ajuste { id: "bienvenida", cat: Categoria::Privacidad, titulo: "Sin experiencia de bienvenida",
        desc: "Evita la pantalla de novedades de Windows tras las actualizaciones.",
        aviso: None, preset: Preset::Seguro,
        cambios: &[Dword { clave: CDM, nombre: "SubscribedContent-310093Enabled", valor: 0, def: Some(1) }] },
    Ajuste { id: "anuncios-explorador", cat: Categoria::Privacidad, titulo: "Sin anuncios en el Explorador",
        desc: "Quita los avisos de proveedores de sincronización (OneDrive) en el Explorador.",
        aviso: None, preset: Preset::Seguro,
        cambios: &[Dword { clave: ADV, nombre: "ShowSyncProviderNotifications", valor: 0, def: Some(1) }] },
    Ajuste { id: "escritura", cat: Categoria::Privacidad, titulo: "Sin recopilación de escritura",
        desc: "Deja de enviar muestras de lo que escribes y de la entrada manuscrita.",
        aviso: None, preset: Preset::Seguro,
        cambios: &[
            Dword { clave: r"HKCU\Software\Microsoft\InputPersonalization", nombre: "RestrictImplicitTextCollection", valor: 1, def: Some(0) },
            Dword { clave: r"HKCU\Software\Microsoft\InputPersonalization", nombre: "RestrictImplicitInkCollection", valor: 1, def: Some(0) },
        ] },
    Ajuste { id: "bing-inicio", cat: Categoria::Privacidad, titulo: "Búsqueda de Inicio sin Bing",
        desc: "La búsqueda de Inicio solo busca en tu PC, sin resultados web.",
        aviso: None, preset: Preset::Seguro,
        cambios: &[Dword { clave: r"HKCU\Software\Policies\Microsoft\Windows\Explorer", nombre: "DisableSearchBoxSuggestions", valor: 1, def: None }] },
    Ajuste { id: "recall", cat: Categoria::Privacidad, titulo: "Desactivar Recall",
        desc: "Directiva que impide guardar capturas de tu actividad (solo en equipos Copilot+).",
        aviso: None, preset: Preset::Seguro,
        cambios: &[Dword { clave: r"HKCU\Software\Policies\Microsoft\Windows\WindowsAI", nombre: "DisableAIDataAnalysis", valor: 1, def: None }] },
    Ajuste { id: "copilot-politica", cat: Categoria::Privacidad, titulo: "Directiva para apagar Copilot",
        desc: "Directiva clásica de Copilot. Para la app nueva, quítala en Debloat.",
        aviso: Some("En versiones recientes puede no tener efecto."), preset: Preset::Ninguno,
        cambios: &[Dword { clave: r"HKCU\Software\Policies\Microsoft\Windows\WindowsCopilot", nombre: "TurnOffWindowsCopilot", valor: 1, def: None }] },
    Ajuste { id: "anuncios-configuracion", cat: Categoria::Privacidad, titulo: "Sin sugerencias en Configuración",
        desc: "Quita el contenido sugerido y las promociones de la app Configuración.",
        aviso: None, preset: Preset::Seguro,
        cambios: &[
            Dword { clave: CDM, nombre: "SubscribedContent-338393Enabled", valor: 0, def: Some(1) },
            Dword { clave: CDM, nombre: "SubscribedContent-353694Enabled", valor: 0, def: Some(1) },
            Dword { clave: CDM, nombre: "SubscribedContent-353696Enabled", valor: 0, def: Some(1) },
        ] },
    Ajuste { id: "seguimiento-apps", cat: Categoria::Privacidad, titulo: "Sin seguimiento de apps abiertas",
        desc: "Inicio deja de guardar qué programas abres para recomendártelos.",
        aviso: None, preset: Preset::Ninguno,
        cambios: &[Dword { clave: ADV, nombre: "Start_TrackProgs", valor: 0, def: Some(1) }] },
    Ajuste { id: "recientes-inicio", cat: Categoria::Privacidad, titulo: "Sin archivos recientes en Inicio",
        desc: "Inicio y el Explorador no muestran los archivos abiertos hace poco.",
        aviso: None, preset: Preset::Ninguno,
        cambios: &[Dword { clave: ADV, nombre: "Start_TrackDocs", valor: 0, def: Some(1) }] },
    Ajuste { id: "recomendaciones-inicio", cat: Categoria::Privacidad, titulo: "Sin recomendaciones de Inicio",
        desc: "Quita consejos, accesos directos y apps nuevas recomendadas en Inicio.",
        aviso: None, preset: Preset::Seguro,
        cambios: &[Dword { clave: ADV, nombre: "Start_IrisRecommendations", valor: 0, def: Some(1) }] },
    Ajuste { id: "ubicacion", cat: Categoria::Privacidad, titulo: "Desactivar ubicación",
        desc: "Directiva que apaga la ubicación para todo el equipo.",
        aviso: Some("El Tiempo, Mapas y Buscar mi dispositivo dejarán de funcionar."), preset: Preset::Ninguno,
        cambios: &[Dword { clave: r"HKLM\SOFTWARE\Policies\Microsoft\Windows\LocationAndSensors", nombre: "DisableLocation", valor: 1, def: None }] },
    Ajuste { id: "feedback", cat: Categoria::Privacidad, titulo: "Sin encuestas de opinión",
        desc: "Windows deja de pedirte valoraciones.",
        aviso: None, preset: Preset::Seguro,
        cambios: &[Dword { clave: r"HKCU\Software\Microsoft\Siuf\Rules", nombre: "NumberOfSIUFInPeriod", valor: 0, def: None }] },
    Ajuste { id: "informes-errores", cat: Categoria::Privacidad, titulo: "Sin informes de errores",
        desc: "No se envían informes cuando una app se cierra de golpe.",
        aviso: Some("Será más difícil diagnosticar cierres inesperados."), preset: Preset::Ninguno,
        cambios: &[
            Dword { clave: r"HKLM\SOFTWARE\Microsoft\Windows\Windows Error Reporting", nombre: "Disabled", valor: 1, def: None },
            Servicio { nombre: "WerSvc", inicio: "Disabled", def: "Manual" },
        ] },

    // ---------------- Rendimiento ----------------
    Ajuste { id: "plan-alto", cat: Categoria::Rendimiento, titulo: "Plan de alto rendimiento",
        desc: "La CPU no baja de frecuencia para ahorrar energía.",
        aviso: Some("Más consumo eléctrico."), preset: Preset::Equilibrado,
        cambios: &[Plan { guid: PLAN_ALTO }] },
    Ajuste { id: "hibernacion", cat: Categoria::Rendimiento, titulo: "Desactivar hibernación",
        desc: "Borra hiberfil.sys y libera varios GB en C:.",
        aviso: Some("También desactiva el Inicio rápido."), preset: Preset::Equilibrado,
        cambios: &[Hibernacion { activar: false }] },
    Ajuste { id: "sysmain", cat: Categoria::Rendimiento, titulo: "Desactivar SysMain (Superfetch)",
        desc: "Deja de precargar apps en memoria. En SSD/NVMe aporta poco.",
        aviso: Some("Puede alargar un poco la primera apertura de apps."), preset: Preset::Ninguno,
        cambios: &[Servicio { nombre: "SysMain", inicio: "Disabled", def: "Automatic" }] },
    Ajuste { id: "efectos", cat: Categoria::Rendimiento, titulo: "Efectos visuales al mínimo",
        desc: "Ajusta Windows para el mejor rendimiento en lugar de la mejor apariencia.",
        aviso: Some("Se aplica al cerrar sesión."), preset: Preset::Rendimiento,
        cambios: &[Dword { clave: r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\VisualEffects", nombre: "VisualFXSetting", valor: 2, def: Some(0) }] },
    Ajuste { id: "transparencia", cat: Categoria::Rendimiento, titulo: "Sin transparencias",
        desc: "Quita el efecto translúcido de la barra y los menús.",
        aviso: None, preset: Preset::Rendimiento,
        cambios: &[Dword { clave: TEMA, nombre: "EnableTransparency", valor: 0, def: Some(1) }] },
    Ajuste { id: "power-throttling", cat: Categoria::Rendimiento, titulo: "Sin limitación de energía en segundo plano",
        desc: "Windows deja de frenar procesos en segundo plano para ahorrar energía.",
        aviso: Some("Más consumo eléctrico."), preset: Preset::Rendimiento,
        cambios: &[Dword { clave: r"HKLM\SYSTEM\CurrentControlSet\Control\Power\PowerThrottling", nombre: "PowerThrottlingOff", valor: 1, def: None }] },

    Ajuste { id: "inicio-rapido", cat: Categoria::Rendimiento, titulo: "Desactivar Inicio rápido",
        desc: "Cada apagado es completo: evita fallos raros de controladores tras encender.",
        aviso: Some("El arranque desde apagado tarda unos segundos más."), preset: Preset::Ninguno,
        cambios: &[Dword { clave: r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Power", nombre: "HiberbootEnabled", valor: 0, def: Some(1) }] },
    Ajuste { id: "retardo-arranque", cat: Categoria::Rendimiento, titulo: "Sin retraso de apps de inicio",
        desc: "Windows abre los programas de arranque sin esperar unos segundos.",
        aviso: None, preset: Preset::Rendimiento,
        cambios: &[Dword { clave: r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize", nombre: "StartupDelayInMSec", valor: 0, def: None }] },
    Ajuste { id: "menus-rapidos", cat: Categoria::Rendimiento, titulo: "Menús más rápidos",
        desc: "Los submenús se abren en 100 ms en lugar de 400 ms.",
        aviso: Some("Se aplica al cerrar sesión."), preset: Preset::Rendimiento,
        cambios: &[Texto { clave: r"HKCU\Control Panel\Desktop", nombre: "MenuShowDelay", valor: "100", def: Some("400") }] },

    // ---------------- Gaming ----------------
    Ajuste { id: "teclas-especiales", cat: Categoria::Gaming, titulo: "Sin aviso de teclas especiales",
        desc: "Pulsar Mayús cinco veces ya no saca la ventana de Teclas especiales en mitad de una partida.",
        aviso: None, preset: Preset::Equilibrado,
        cambios: &[Texto { clave: r"HKCU\Control Panel\Accessibility\StickyKeys", nombre: "Flags", valor: "506", def: Some("510") }] },
    Ajuste { id: "modo-juego", cat: Categoria::Gaming, titulo: "Modo juego",
        desc: "Windows da prioridad al juego y pausa algunas tareas en segundo plano.",
        aviso: None, preset: Preset::Equilibrado,
        cambios: &[Dword { clave: r"HKCU\Software\Microsoft\GameBar", nombre: "AutoGameModeEnabled", valor: 1, def: None }] },
    Ajuste { id: "grabacion-fondo", cat: Categoria::Gaming, titulo: "Sin grabación en segundo plano",
        desc: "Desactiva la grabación continua de partidas. La Game Bar sigue funcionando.",
        aviso: None, preset: Preset::Equilibrado,
        cambios: &[
            Dword { clave: r"HKCU\System\GameConfigStore", nombre: "GameDVR_Enabled", valor: 0, def: Some(1) },
            Dword { clave: r"HKCU\Software\Microsoft\Windows\CurrentVersion\GameDVR", nombre: "AppCaptureEnabled", valor: 0, def: None },
        ] },
    Ajuste { id: "hags", cat: Categoria::Gaming, titulo: "Programación de GPU por hardware",
        desc: "La gráfica gestiona su propia memoria y puede reducir la latencia.",
        aviso: Some("Requiere reiniciar y una GPU compatible."), preset: Preset::Gaming,
        cambios: &[Dword { clave: r"HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers", nombre: "HwSchMode", valor: 2, def: None }] },
    Ajuste { id: "raton", cat: Categoria::Gaming, titulo: "Sin aceleración del ratón",
        desc: "El cursor se mueve igual sin importar la velocidad: mejor puntería.",
        aviso: None, preset: Preset::Gaming,
        cambios: &[
            Texto { clave: r"HKCU\Control Panel\Mouse", nombre: "MouseSpeed", valor: "0", def: Some("1") },
            Texto { clave: r"HKCU\Control Panel\Mouse", nombre: "MouseThreshold1", valor: "0", def: Some("6") },
            Texto { clave: r"HKCU\Control Panel\Mouse", nombre: "MouseThreshold2", valor: "0", def: Some("10") },
        ] },
    Ajuste { id: "tdr", cat: Categoria::Gaming, titulo: "Más margen de recuperación de GPU",
        desc: "Windows espera 8 s (en lugar de 2) antes de reiniciar el driver si la GPU tarda en responder.",
        aviso: Some("Requiere reiniciar."), preset: Preset::Gaming,
        cambios: &[Dword { clave: r"HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers", nombre: "TdrDelay", valor: 8, def: None }] },
    Ajuste { id: "pcie", cat: Categoria::Gaming, titulo: "PCIe sin ahorro de energía",
        desc: "Desactiva la gestión de energía del enlace PCIe en el plan activo (menos latencia de la GPU).",
        aviso: Some("Se aplica al plan de energía activo."), preset: Preset::Rendimiento,
        cambios: &[Powercfg { sub: "SUB_PCIEXPRESS", ajuste: "ASPM", valor: 0, def: 1 }] },
    Ajuste { id: "prioridad-juegos", cat: Categoria::Gaming, titulo: "Prioridad de la tarea Juegos",
        desc: "Sube la prioridad que el programador multimedia de Windows da a los juegos (2 → 6, Medium → High).",
        aviso: Some("Efecto pequeño; mídelo antes y después."), preset: Preset::Gaming,
        cambios: &[
            Dword { clave: r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games", nombre: "Priority", valor: 6, def: Some(2) },
            Texto { clave: r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games", nombre: "Scheduling Category", valor: "High", def: Some("Medium") },
            Texto { clave: r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games", nombre: "SFIO Priority", valor: "High", def: Some("Normal") },
        ] },
    Ajuste { id: "reparto-cpu", cat: Categoria::Gaming, titulo: "Reparto de CPU para la ventana activa",
        desc: "Turnos de CPU cortos y con ventaja para el programa en primer plano (Win32PrioritySeparation 2 → 38).",
        aviso: Some("Efecto pequeño; mídelo antes y después."), preset: Preset::Gaming,
        cambios: &[Dword { clave: r"HKLM\SYSTEM\CurrentControlSet\Control\PriorityControl", nombre: "Win32PrioritySeparation", valor: 38, def: Some(2) }] },
    Ajuste { id: "respuesta-sistema", cat: Categoria::Gaming, titulo: "Prioridad multimedia",
        desc: "Reserva menos CPU para tareas de fondo mientras juegas (20 % → 10 %).",
        aviso: Some("Efecto pequeño; mídelo antes y después."), preset: Preset::Gaming,
        cambios: &[Dword { clave: MULTI, nombre: "SystemResponsiveness", valor: 10, def: Some(20) }] },

    // ---------------- Servicios ----------------
    servicio!("svc-spooler", "Spooler", "Cola de impresión", "Solo hace falta si tienes impresora.", "Automatic", Some("Deja de funcionar Imprimir en PDF.")),
    servicio!("svc-fax", "Fax", "Fax", "Servicio de fax.", "Manual", None),
    servicio!("svc-printnotify", "PrintNotify", "Notificaciones de impresora", "Avisos de impresoras.", "Manual", None),
    servicio!("svc-stisvc", "stisvc", "Escáneres (WIA)", "Adquisición de imágenes de escáneres.", "Manual", None),
    servicio!("svc-scardsvr", "SCardSvr", "Tarjetas inteligentes", "Lectores de tarjetas inteligentes.", "Manual", None),
    servicio!("svc-scdeviceenum", "ScDeviceEnum", "Enumeración de tarjetas", "Detecta tarjetas inteligentes.", "Manual", None),
    servicio!("svc-scpolicy", "SCPolicySvc", "Directiva de tarjetas", "Bloqueo al retirar la tarjeta inteligente.", "Manual", None),
    servicio!("svc-mapsbroker", "MapsBroker", "Mapas descargados", "Actualiza mapas sin conexión.", "Automatic", None),
    servicio!("svc-retaildemo", "RetailDemo", "Modo demostración", "Modo de exposición de tiendas.", "Manual", None),
    servicio!("svc-remoteregistry", "RemoteRegistry", "Registro remoto", "Permite editar el registro desde la red.", "Disabled", None),
    servicio!("svc-phonesvc", "PhoneSvc", "Telefonía", "Estado de telefonía del equipo.", "Manual", None),
    servicio!("svc-wisvc", "wisvc", "Windows Insider", "Programa Insider.", "Manual", None),
    servicio!("svc-wallet", "WalletService", "Cartera", "Servicio de cartera de Windows.", "Manual", None),
    servicio!("svc-wappush", "dmwappushservice", "Mensajes WAP Push", "Enrutamiento de mensajes de dispositivos.", "Manual", None),
    servicio!("svc-diaghub", "diagnosticshub.standardcollector.service", "Recolector de diagnósticos", "Recoge trazas de diagnóstico.", "Manual", None),
    servicio!("svc-wsearch", "WSearch", "Búsqueda de Windows", "Indexa tus archivos para buscarlos más rápido.", "Automatic", Some("La búsqueda de archivos será más lenta.")),
    servicio!("svc-wmpnetwork", "WMPNetworkSvc", "Compartir multimedia", "Comparte la biblioteca del Reproductor en la red.", "Manual", None),
    servicio!("svc-wpcmon", "WpcMonSvc", "Control parental", "Restricciones de Microsoft Family.", "Manual", None),
    servicio!("svc-csc", "CscService", "Archivos sin conexión", "Copias locales de carpetas de red.", "Manual", None),
    servicio!("svc-snmptrap", "SNMPTRAP", "Capturas SNMP", "Recibe avisos SNMP de la red.", "Manual", None),
    servicio!("svc-pca", "PcaSvc", "Asistente de compatibilidad", "Avisa de problemas con programas antiguos.", "Automatic", Some("No avisará si un programa antiguo falla.")),
    servicio!("svc-termservice", "TermService", "Escritorio remoto entrante", "Permite conectarse a este PC por Escritorio remoto.", "Manual", Some("Desactívalo solo si no usas Escritorio remoto para entrar a este PC.")),
    servicio!("svc-lfsvc", "lfsvc", "Geolocalización", "Ubicación del equipo para apps.", "Manual", Some("El Tiempo y Mapas no sabrán dónde estás.")),
    servicio!("svc-rpclocator", "RpcLocator", "Localizador RPC", "Servicio heredado sin uso en equipos de casa.", "Manual", None),
    servicio!("svc-assignedaccess", "AssignedAccessManagerSvc", "Modo quiosco", "Equipos de acceso asignado (tiendas, quioscos).", "Manual", None),
    servicio!("svc-semgr", "SEMgrSvc", "Pagos y NFC", "Pagos con NFC y elementos seguros.", "Manual", None),
    servicio!("svc-wlpasvc", "wlpasvc", "Perfiles eSIM", "Gestión de eSIM para datos móviles.", "Manual", None),
    servicio!("svc-trkwks", "TrkWks", "Vínculos NTFS", "Sigue accesos directos de archivos movidos en red.", "Automatic", None),
    servicio!("svc-wiarpc", "WiaRpc", "Eventos de escáner", "Botones de escáneres y cámaras antiguas.", "Manual", None),
    servicio!("svc-edgeupdate", "edgeupdate", "Actualizador de Edge", "Actualiza Microsoft Edge en segundo plano.", "Automatic", Some("Edge dejará de recibir parches de seguridad solo.")),
    servicio!("svc-edgeupdatem", "edgeupdatem", "Actualizador de Edge (programado)", "Segunda tarea de actualización de Edge.", "Manual", Some("Edge dejará de recibir parches de seguridad solo.")),

    // ---------------- Permisos de apps ----------------
    permiso!("perm-camara", "webcam", "Bloquear cámara", "Ninguna app podrá usar la cámara.", Some("Discord, Teams o el navegador no podrán usar la webcam.")),
    permiso!("perm-microfono", "microphone", "Bloquear micrófono", "Ninguna app podrá usar el micrófono.", Some("Discord, juegos con chat de voz y llamadas se quedarán sin micro.")),
    permiso!("perm-ubicacion", "location", "Bloquear ubicación", "Las apps no sabrán dónde estás.", Some("El Tiempo y Mapas pierden la ubicación.")),
    permiso!("perm-contactos", "contacts", "Bloquear contactos", "Las apps no pueden leer tus contactos.", None),
    permiso!("perm-correo", "email", "Bloquear correo", "Las apps no pueden leer tu correo.", None),
    permiso!("perm-calendario", "appointments", "Bloquear calendario", "Las apps no pueden leer tus citas.", None),
    permiso!("perm-llamadas", "phoneCallHistory", "Bloquear historial de llamadas", "Las apps no ven tus llamadas.", None),
    permiso!("perm-mensajes", "chat", "Bloquear mensajes", "Las apps no leen tus SMS o MMS.", None),
    permiso!("perm-telefono", "phoneCall", "Bloquear llamadas telefónicas", "Las apps no pueden hacer llamadas.", None),
    permiso!("perm-cuenta", "userAccountInformation", "Bloquear información de la cuenta", "Las apps no ven tu nombre ni tu foto.", None),
    permiso!("perm-tareas", "userDataTasks", "Bloquear tareas", "Las apps no leen tus listas de tareas.", None),
    permiso!("perm-diagnostico", "appDiagnostics", "Bloquear diagnóstico de otras apps", "Una app no puede espiar qué hacen las demás.", None),
    permiso!("perm-radios", "radios", "Bloquear control de radios", "Las apps no pueden encender o apagar el Bluetooth o el Wi-Fi.", None),
    permiso!("perm-movimiento", "activity", "Bloquear movimiento", "Las apps no leen sensores de actividad.", None),
    permiso!("perm-ia", "systemAIModels", "Bloquear modelos de IA del sistema", "Las apps no pueden usar la IA local de Windows.", None),
    Ajuste { id: "apps-fondo-politica", cat: Categoria::Permisos, titulo: "Prohibir apps en segundo plano (directiva)",
        desc: "Las apps de la Store no se ejecutan en segundo plano.",
        aviso: Some("Puede quitarte notificaciones de Xbox, Teléfono o el Correo."), preset: Preset::Ninguno,
        cambios: &[Dword { clave: r"HKLM\SOFTWARE\Policies\Microsoft\Windows\AppPrivacy", nombre: "LetAppsRunInBackground", valor: 2, def: None }] },

    // ---------------- Interfaz ----------------
    Ajuste { id: "extensiones", cat: Categoria::Interfaz, titulo: "Mostrar extensiones de archivo",
        desc: "Ves .exe, .txt, .ps1… y evitas abrir archivos disfrazados.",
        aviso: None, preset: Preset::Equilibrado,
        cambios: &[Dword { clave: ADV, nombre: "HideFileExt", valor: 0, def: Some(1) }] },
    Ajuste { id: "ocultos", cat: Categoria::Interfaz, titulo: "Mostrar archivos ocultos",
        desc: "El Explorador muestra archivos y carpetas ocultos.",
        aviso: None, preset: Preset::Ninguno,
        cambios: &[Dword { clave: ADV, nombre: "Hidden", valor: 1, def: Some(2) }] },
    Ajuste { id: "menu-clasico", cat: Categoria::Interfaz, titulo: "Menú contextual clásico",
        desc: "El clic derecho muestra todas las opciones sin \"Mostrar más opciones\".",
        aviso: Some("Se ve al reiniciar el Explorador o la sesión."), preset: Preset::Ninguno,
        cambios: &[Clave { clave: r"HKCU\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32" }] },
    Ajuste { id: "barra-izquierda", cat: Categoria::Interfaz, titulo: "Barra de tareas a la izquierda",
        desc: "Alinea los iconos a la izquierda, como en Windows 10.",
        aviso: None, preset: Preset::Ninguno,
        cambios: &[Dword { clave: ADV, nombre: "TaskbarAl", valor: 0, def: Some(1) }] },
    Ajuste { id: "vista-tareas", cat: Categoria::Interfaz, titulo: "Ocultar Vista de tareas",
        desc: "Quita el botón de escritorios virtuales de la barra.",
        aviso: None, preset: Preset::Ninguno,
        cambios: &[Dword { clave: ADV, nombre: "ShowTaskViewButton", valor: 0, def: Some(1) }] },
    Ajuste { id: "busqueda-icono", cat: Categoria::Interfaz, titulo: "Búsqueda como icono",
        desc: "Sustituye el cuadro de búsqueda de la barra por un icono.",
        aviso: None, preset: Preset::Ninguno,
        cambios: &[Dword { clave: r"HKCU\Software\Microsoft\Windows\CurrentVersion\Search", nombre: "SearchboxTaskbarMode", valor: 1, def: None }] },
    Ajuste { id: "este-equipo", cat: Categoria::Interfaz, titulo: "Explorador abre en Este equipo",
        desc: "Al abrir el Explorador ves tus discos en lugar de Inicio.",
        aviso: None, preset: Preset::Ninguno,
        cambios: &[Dword { clave: ADV, nombre: "LaunchTo", valor: 1, def: None }] },
    Ajuste { id: "modo-oscuro", cat: Categoria::Interfaz, titulo: "Modo oscuro",
        desc: "Tema oscuro para Windows y las apps.",
        aviso: None, preset: Preset::Ninguno,
        cambios: &[
            Dword { clave: TEMA, nombre: "AppsUseLightTheme", valor: 0, def: Some(1) },
            Dword { clave: TEMA, nombre: "SystemUsesLightTheme", valor: 0, def: Some(1) },
        ] },
    Ajuste { id: "segundos", cat: Categoria::Interfaz, titulo: "Segundos en el reloj",
        desc: "El reloj de la barra muestra los segundos.",
        aviso: None, preset: Preset::Ninguno,
        cambios: &[Dword { clave: ADV, nombre: "ShowSecondsInSystemClock", valor: 1, def: None }] },
    Ajuste { id: "finalizar-tarea", cat: Categoria::Interfaz, titulo: "\"Finalizar tarea\" en la barra",
        desc: "Clic derecho en una app de la barra para cerrarla a la fuerza.",
        aviso: None, preset: Preset::Ninguno,
        cambios: &[Dword { clave: r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarDeveloperSettings", nombre: "TaskbarEndTask", valor: 1, def: None }] },
    Ajuste { id: "boton-copilot", cat: Categoria::Interfaz, titulo: "Ocultar botón de Copilot",
        desc: "Quita el botón de Copilot de la barra de tareas.",
        aviso: None, preset: Preset::Ninguno,
        cambios: &[Dword { clave: ADV, nombre: "ShowCopilotButton", valor: 0, def: None }] },
    Ajuste { id: "ruta-completa", cat: Categoria::Interfaz, titulo: "Ruta completa en el Explorador",
        desc: "La barra de título del Explorador muestra la ruta entera de la carpeta.",
        aviso: None, preset: Preset::Ninguno,
        cambios: &[Dword { clave: r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\CabinetState", nombre: "FullPath", valor: 1, def: Some(0) }] },
    Ajuste { id: "rutas-largas", cat: Categoria::Interfaz, titulo: "Rutas largas (más de 260 caracteres)",
        desc: "Evita errores en proyectos con carpetas muy anidadas (node_modules, cargo…).",
        aviso: None, preset: Preset::Equilibrado,
        cambios: &[Dword { clave: r"HKLM\SYSTEM\CurrentControlSet\Control\FileSystem", nombre: "LongPathsEnabled", valor: 1, def: Some(0) }] },

    // ---------------- Red ----------------
    Ajuste { id: "p2p", cat: Categoria::Red, titulo: "Actualizaciones sin P2P",
        desc: "Windows deja de subir actualizaciones a otros PCs. Update sigue igual.",
        aviso: None, preset: Preset::Seguro,
        cambios: &[Dword { clave: r"HKLM\SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization", nombre: "DODownloadMode", valor: 0, def: None }] },
    Ajuste { id: "network-throttling", cat: Categoria::Red, titulo: "Sin límite de red multimedia",
        desc: "Quita el límite que Windows pone al tráfico de red mientras suena audio o vídeo.",
        aviso: Some("Efecto pequeño; mídelo antes y después."), preset: Preset::Gaming,
        cambios: &[Dword { clave: MULTI, nombre: "NetworkThrottlingIndex", valor: 0xFFFF_FFFF, def: Some(10) }] },
    Ajuste { id: "llmnr", cat: Categoria::Red, titulo: "Desactivar LLMNR",
        desc: "Protocolo antiguo de nombres en la red local, usado en algunos ataques.",
        aviso: Some("No toca tu adaptador Ethernet ni su DNS."), preset: Preset::Ninguno,
        cambios: &[Dword { clave: r"HKLM\SOFTWARE\Policies\Microsoft\Windows NT\DNSClient", nombre: "EnableMulticast", valor: 0, def: None }] },
    // ----- Añadidos de WinUtil (Chris Titus Tech, MIT) y documentación de Microsoft -----
    Ajuste { id: "actividad-subida", cat: Categoria::Privacidad, titulo: "No subir el historial de actividad",
        desc: "Windows deja de enviar a Microsoft lo que haces (apps y archivos abiertos).",
        aviso: None, preset: Preset::Seguro,
        cambios: &[Dword { clave: r"HKLM\SOFTWARE\Policies\Microsoft\Windows\System", nombre: "UploadUserActivities", valor: 0, def: None }] },
    Ajuste { id: "voz-online", cat: Categoria::Privacidad, titulo: "Sin reconocimiento de voz en línea",
        desc: "La voz no se envía a la nube de Microsoft. El dictado local sigue funcionando.",
        aviso: None, preset: Preset::Seguro,
        cambios: &[Dword { clave: r"HKCU\Software\Microsoft\Speech_OneCore\Settings\OnlineSpeechPrivacy", nombre: "HasAccepted", valor: 0, def: None }] },
    Ajuste { id: "mejora-escritura", cat: Categoria::Privacidad, titulo: "No enviar datos de escritura",
        desc: "Windows deja de enviar lo que escribes para «mejorar» el teclado y la escritura a mano.",
        aviso: None, preset: Preset::Seguro,
        cambios: &[
            Dword { clave: r"HKCU\Software\Microsoft\Input\TIPC", nombre: "Enabled", valor: 0, def: None },
            Dword { clave: r"HKCU\Software\Microsoft\InputPersonalization\TrainedDataStore", nombre: "HarvestContacts", valor: 0, def: None },
        ] },
    Ajuste { id: "bing-busqueda", cat: Categoria::Privacidad, titulo: "Búsqueda sin resultados de Bing",
        desc: "El buscador de Inicio solo busca en tu PC, sin mandar lo que escribes a Bing.",
        aviso: None, preset: Preset::Seguro,
        cambios: &[Dword { clave: r"HKCU\Software\Microsoft\Windows\CurrentVersion\Search", nombre: "BingSearchEnabled", valor: 0, def: None }] },
    Ajuste { id: "apps-promocionadas", cat: Categoria::Privacidad, titulo: "Sin apps promocionadas",
        desc: "Evita que Windows instale o sugiera apps patrocinadas de la Store.",
        aviso: Some("En Windows Pro la directiva puede aplicarse solo en parte."), preset: Preset::Seguro,
        cambios: &[Dword { clave: r"HKLM\SOFTWARE\Policies\Microsoft\Windows\CloudContent", nombre: "DisableWindowsConsumerFeatures", valor: 1, def: None }] },
    Ajuste { id: "apps-dispositivos", cat: Categoria::Privacidad, titulo: "Sin apps del fabricante al conectar dispositivos",
        desc: "Al enchufar un monitor, ratón o impresora, Windows no descarga apps ni anuncios del fabricante.",
        aviso: Some("Los drivers siguen llegando por Windows Update."), preset: Preset::Equilibrado,
        cambios: &[Dword { clave: r"HKLM\SOFTWARE\Policies\Microsoft\Windows\Device Metadata", nombre: "PreventDeviceMetadataFromNetwork", valor: 1, def: None }] },
    Ajuste { id: "wpbt", cat: Categoria::Privacidad, titulo: "Bloquear programas del fabricante en la BIOS (WPBT)",
        desc: "Impide que la placa base instale programas propios al arrancar Windows.",
        aviso: Some("Algunos antirrobo de portátiles dejan de reinstalarse solos."), preset: Preset::Ninguno,
        cambios: &[Dword { clave: r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager", nombre: "DisableWpbtExecution", valor: 1, def: None }] },
    Ajuste { id: "animaciones", cat: Categoria::Rendimiento, titulo: "Sin animaciones de ventanas y barra de tareas",
        desc: "Quita animaciones al minimizar, sombras de iconos, vista previa del escritorio y arrastre con contenido.",
        aviso: Some("Windows se ve más simple. Se aplica al cerrar sesión."), preset: Preset::Rendimiento,
        cambios: &[
            Texto { clave: r"HKCU\Control Panel\Desktop", nombre: "DragFullWindows", valor: "0", def: Some("1") },
            Texto { clave: r"HKCU\Control Panel\Desktop\WindowMetrics", nombre: "MinAnimate", valor: "0", def: Some("1") },
            Dword { clave: ADV, nombre: "ListviewAlphaSelect", valor: 0, def: Some(1) },
            Dword { clave: ADV, nombre: "ListviewShadow", valor: 0, def: Some(1) },
            Dword { clave: ADV, nombre: "TaskbarAnimations", valor: 0, def: Some(1) },
            Dword { clave: r"HKCU\Software\Microsoft\Windows\DWM", nombre: "EnableAeroPeek", valor: 0, def: Some(1) },
        ] },
    Ajuste { id: "nucleos-despiertos", cat: Categoria::Rendimiento, titulo: "Núcleos de CPU siempre despiertos",
        desc: "Desactiva el aparcamiento de núcleos (CPMINCORES al 100 %): menos tirones cuando la carga sube de golpe.",
        aviso: Some("Algo más de consumo en reposo. Se aplica al plan de energía activo."), preset: Preset::Rendimiento,
        cambios: &[Powercfg { sub: "SUB_PROCESSOR", ajuste: "0cc5b647-c1df-4637-891a-dec35c318583", valor: 100, def: 10 }] },
    Ajuste { id: "usb-sin-suspension", cat: Categoria::Gaming, titulo: "USB sin suspensión selectiva",
        desc: "Windows no duerme los puertos USB: evita microcortes del ratón, teclado o mando.",
        aviso: Some("Solo enchufado. Se aplica al plan de energía activo."), preset: Preset::Gaming,
        cambios: &[Powercfg { sub: "2a737441-1930-4402-8d77-b2bebba308a3", ajuste: "48e6b7a6-50f5-4782-a5d4-53bb8f07e226", valor: 0, def: 1 }] },
    Ajuste { id: "juegos-ventana", cat: Categoria::Gaming, titulo: "Optimizaciones para juegos en ventana",
        desc: "Modelo de presentación nuevo para juegos DirectX 10/11 en ventana o sin bordes: menos latencia, Auto HDR y VRR.",
        aviso: Some("Sustituye otros ajustes gráficos globales guardados en esa clave mientras esté puesto."), preset: Preset::Gaming,
        cambios: &[Texto { clave: r"HKCU\Software\Microsoft\DirectX\UserGpuPreferences", nombre: "DirectXUserGlobalSettings", valor: "SwapEffectUpgradeEnable=1;", def: None }] },
    Ajuste { id: "teclado-rapido", cat: Categoria::Gaming, titulo: "Repetición de teclas más rápida",
        desc: "Reduce la espera antes de que una tecla mantenida empiece a repetirse.",
        aviso: None, preset: Preset::Gaming,
        cambios: &[Texto { clave: r"HKCU\Control Panel\Keyboard", nombre: "KeyboardDelay", valor: "0", def: Some("1") }] },
    Ajuste { id: "pantallazo-detallado", cat: Categoria::Interfaz, titulo: "Pantallazo azul con detalles",
        desc: "Muestra el código y el driver culpable en lugar de solo la carita triste.",
        aviso: None, preset: Preset::Ninguno,
        cambios: &[
            Dword { clave: r"HKLM\SYSTEM\CurrentControlSet\Control\CrashControl", nombre: "DisplayParameters", valor: 1, def: Some(0) },
            Dword { clave: r"HKLM\SYSTEM\CurrentControlSet\Control\CrashControl", nombre: "DisableEmoticon", valor: 1, def: Some(0) },
        ] },
    Ajuste { id: "bloq-num", cat: Categoria::Interfaz, titulo: "Bloq Num activado al iniciar",
        desc: "El teclado numérico funciona desde que inicias sesión.",
        aviso: None, preset: Preset::Ninguno,
        cambios: &[Texto { clave: r"HKCU\Control Panel\Keyboard", nombre: "InitialKeyboardIndicators", valor: "2", def: Some("0") }] },
    Ajuste { id: "barras-visibles", cat: Categoria::Interfaz, titulo: "Barras de desplazamiento siempre visibles",
        desc: "Las barras no se esconden cuando no mueves el ratón.",
        aviso: None, preset: Preset::Ninguno,
        cambios: &[Dword { clave: r"HKCU\Control Panel\Accessibility", nombre: "DynamicScrollbars", valor: 0, def: Some(1) }] },
    Ajuste { id: "explorador-limpio", cat: Categoria::Interfaz, titulo: "Explorador sin Inicio ni Galería",
        desc: "Quita «Inicio» y «Galería» del panel lateral del Explorador de archivos.",
        aviso: Some("Reinicia el Explorador para verlo."), preset: Preset::Ninguno,
        cambios: &[
            Dword { clave: r"HKCU\Software\Classes\CLSID\{f874310e-b6b7-47dc-bc84-b9e6b38f5903}", nombre: "System.IsPinnedToNameSpaceTree", valor: 0, def: None },
            Dword { clave: r"HKCU\Software\Classes\CLSID\{e88865ea-0e1c-4e20-9aa6-edcd0212c87c}", nombre: "System.IsPinnedToNameSpaceTree", valor: 0, def: None },
        ] },
    // ----- Navegadores (políticas oficiales; se deshacen borrando el valor) -----
    politica!("edge-barra-lateral", EDGE, "HubsSidebarEnabled", 0, "Edge: sin barra lateral", "Oculta la barra lateral de Edge (accesos a apps y herramientas)."),
    politica!("edge-copilot", EDGE, "Microsoft365CopilotChatIconEnabled", 0, "Edge: sin icono de Copilot", "Quita el botón de Copilot de la barra de herramientas de Edge."),
    politica!("edge-compras", EDGE, "EdgeShoppingAssistantEnabled", 0, "Edge: sin asistente de compras", "Desactiva comparador de precios, cupones y reembolsos en tiendas."),
    politica!("edge-precarga", EDGE, "StartupBoostEnabled", 0, "Edge: no precargar al iniciar Windows", "Edge deja de arrancar en segundo plano al encender el PC. Libera RAM y CPU al inicio."),
    politica!("edge-segundo-plano", EDGE, "BackgroundModeEnabled", 0, "Edge: no seguir abierto al cerrarlo", "Edge se cierra del todo en lugar de quedarse en segundo plano."),
    politica!("edge-recomendaciones", EDGE, "ShowRecommendationsEnabled", 0, "Edge: sin recomendaciones", "Sin avisos ni sugerencias de funciones de Microsoft Edge."),
    politica!("brave-rewards", BRAVE, "BraveRewardsDisabled", 1, "Brave: sin Rewards", "Quita Brave Rewards y sus anuncios."),
    politica!("brave-wallet", BRAVE, "BraveWalletDisabled", 1, "Brave: sin Wallet", "Quita la cartera de criptomonedas integrada."),
    politica!("brave-vpn", BRAVE, "BraveVPNDisabled", 1, "Brave: sin VPN", "Quita el botón y los avisos de Brave VPN."),
    politica!("brave-leo", BRAVE, "BraveAIChatEnabled", 0, "Brave: sin Leo (IA)", "Desactiva el asistente de IA Leo."),
    politica!("firefox-telemetria", FIREFOX, "DisableTelemetry", 1, "Firefox: sin telemetría", "Firefox deja de recoger y enviar datos de uso."),
    politica!("firefox-estudios", FIREFOX, "DisableFirefoxStudies", 1, "Firefox: sin estudios", "Firefox no instala estudios ni experimentos (Shield)."),
];

pub fn buscar(id: &str) -> Option<&'static Ajuste> {
    AJUSTES.iter().find(|a| a.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn ids_unicos() {
        let mut v = HashSet::new();
        for a in AJUSTES {
            assert!(v.insert(a.id), "id repetido: {}", a.id);
        }
        assert!(AJUSTES.len() >= 45);
    }

    #[test]
    fn no_toca_lo_prohibido() {
        let prohibidos = [
            "windefend", "wuauserv", "wdnissvc", "sense", "xblauthmanager", "xblgamesave", "xboxnetapisvc",
            "xboxgipsvc", "gamingservices", "clicktorunsvc", "lxssmanager", "audiosrv", "bthserv", "usosvc",
        ];
        for a in AJUSTES {
            for c in a.cambios {
                if let Some(n) = c.clave_servicio() {
                    assert!(!prohibidos.contains(&n.to_lowercase().as_str()), "{} toca {n}", a.id);
                }
            }
        }
    }

    #[test]
    fn todas_las_categorias_tienen_ajustes() {
        for c in Categoria::TODAS {
            assert!(AJUSTES.iter().any(|a| a.cat == c), "{} vacía", c.nombre());
        }
    }

    #[test]
    fn politicas_de_navegador_bien_clasificadas() {
        let navs: Vec<&Ajuste> = AJUSTES.iter().filter(|a| a.cat == Categoria::Navegadores).collect();
        assert_eq!(navs.len(), 12);
        for a in navs {
            let n = navegador(a).unwrap_or_else(|| panic!("{} sin navegador", a.id));
            assert!(a.id.starts_with(&n.to_lowercase()), "{} no es de {n}", a.id);
            assert_eq!(a.preset, Preset::Ninguno, "{} no debe ir en presets", a.id);
        }
    }

    #[test]
    fn modos_acumulativos_y_con_contenido() {
        let mut anterior = 0;
        for m in Preset::MODOS {
            let n = AJUSTES.iter().filter(|a| a.preset != Preset::Ninguno && a.preset <= m).count();
            assert!(n > anterior, "{m:?} debe añadir ajustes al modo anterior");
            anterior = n;
        }
    }

    #[test]
    fn ningun_modo_toca_servicios_ni_permisos() {
        for a in AJUSTES.iter().filter(|a| a.preset != Preset::Ninguno) {
            assert!(!matches!(a.cat, Categoria::Servicios | Categoria::Permisos | Categoria::Navegadores), "{} no debe ir en un modo", a.id);
        }
    }

    /// Las líneas rojas de NexWin11-OS (nextools/src/redlines.rs) son más estrictas: NexosOptimatus va en esa ISO
    /// y no puede saltárselas. Servicios y rutas de registro que nunca se tocan.
    #[test]
    fn respeta_las_lineas_rojas_de_nexwin11() {
        let servicios = [
            "windefend", "sense", "wdfilter", "wdboot", "wdnisdrv", "wdnissvc", "securityhealthservice", "wscsvc", "mdcoresvc",
            "wuauserv", "usosvc", "waasmedicsvc", "bits", "trustedinstaller", "cryptsvc", "dosvc",
            "xblauthmanager", "xblgamesave", "xboxnetapisvc", "xboxgipsvc", "gamingservices", "gamingservicesnet",
            "clicktorunsvc", "officesvc",
        ];
        let rutas = [
            "\\windows defender", "\\microsoft defender", "\\windows security", "\\security center", "\\microsoft\\office",
            "\\clicktorun", "\\xbox", "\\gamingservices", "winsxs", "\\component based servicing", "\\sidebyside",
        ];
        for a in AJUSTES {
            for c in a.cambios {
                match c {
                    Cambio::Servicio { nombre, .. } => {
                        assert!(!servicios.contains(&nombre.to_lowercase().as_str()), "{} toca el servicio protegido {nombre}", a.id)
                    }
                    Cambio::Dword { clave, .. } | Cambio::Texto { clave, .. } | Cambio::Clave { clave } => {
                        let k = clave.to_lowercase();
                        for r in rutas {
                            assert!(!k.contains(r), "{} toca una ruta protegida: {clave}", a.id);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}
