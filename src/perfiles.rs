//! Perfiles por juego: qué hacer al lanzar, mientras se juega y al cerrar.
//! Todo lo temporal (plan de energía, servicios pausados) se deshace al cerrar el juego.

use crate::juegos::{self, Juego};
use crate::motor::{self, PLAN_ALTO};
use crate::sistema::{ejecutar, powershell};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Prioridad del proceso del juego (Image File Execution Options\PerfOptions\CpuPriorityClass).
/// Windows la aplica al arrancar el .exe; la app no toca el proceso en ejecución.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Prioridad {
    #[default]
    Normal,
    SobreNormal,
    Alta,
}

impl Prioridad {
    pub const TODAS: [Prioridad; 3] = [Prioridad::Normal, Prioridad::SobreNormal, Prioridad::Alta];
    pub fn nombre(self) -> &'static str {
        match self {
            Prioridad::Normal => "Normal",
            Prioridad::SobreNormal => "Superior a la normal",
            Prioridad::Alta => "Alta",
        }
    }
    /// Valores documentados de CpuPriorityClass: 2 normal, 6 superior a la normal, 3 alta.
    fn clase(self) -> u32 {
        match self {
            Prioridad::Normal => 2,
            Prioridad::SobreNormal => 6,
            Prioridad::Alta => 3,
        }
    }
    fn texto(self) -> &'static str {
        match self {
            Prioridad::Normal => "normal",
            Prioridad::SobreNormal => "superior",
            Prioridad::Alta => "alta",
        }
    }
    fn desde(t: &str) -> Self {
        match t {
            "superior" => Prioridad::SobreNormal,
            "alta" => Prioridad::Alta,
            _ => Prioridad::Normal,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Perfil {
    pub exe: Option<String>,
    pub prioridad: Prioridad,
    pub plan_maximo: bool,
    pub vaciar_dns: bool,
    pub pausar_servicios: bool,
    pub sin_freno: bool,
    /// Liberar RAM en espera al lanzar y cuando quede poca durante la partida.
    pub liberar_ram: bool,
    pub argumentos: String,
}

impl Default for Perfil {
    fn default() -> Self {
        Perfil {
            exe: None,
            prioridad: Prioridad::Normal,
            plan_maximo: true,
            vaciar_dns: true,
            pausar_servicios: false,
            sin_freno: true,
            liberar_ram: false,
            argumentos: String::new(),
        }
    }
}

/// Servicios que se pausan durante la partida y se vuelven a arrancar al cerrar el juego.
pub const SERVICIOS_PAUSA: [(&str, &str); 2] = [("WSearch", "Búsqueda de Windows"), ("SysMain", "SysMain")];

// ---------- Guardar y cargar ----------

fn ruta() -> PathBuf {
    motor::ruta_diario().with_file_name("perfiles.txt")
}

/// Formato: una línea por campo -> juego \t campo \t valor
pub fn serializar(perfiles: &HashMap<String, Perfil>) -> String {
    let mut claves: Vec<&String> = perfiles.keys().collect();
    claves.sort();
    let mut s = String::new();
    for k in claves {
        let p = &perfiles[k];
        let b = |v: bool| if v { "1" } else { "0" };
        s += &format!("{k}\texe\t{}\n", p.exe.clone().unwrap_or_default());
        s += &format!("{k}\tprioridad\t{}\n", p.prioridad.texto());
        s += &format!("{k}\tplan\t{}\n", b(p.plan_maximo));
        s += &format!("{k}\tdns\t{}\n", b(p.vaciar_dns));
        s += &format!("{k}\tservicios\t{}\n", b(p.pausar_servicios));
        s += &format!("{k}\tfreno\t{}\n", b(p.sin_freno));
        s += &format!("{k}\tram\t{}\n", b(p.liberar_ram));
        s += &format!("{k}\targs\t{}\n", p.argumentos.replace(['\t', '\n'], " "));
    }
    s
}

pub fn interpretar(t: &str) -> HashMap<String, Perfil> {
    let mut m: HashMap<String, Perfil> = HashMap::new();
    for l in t.lines() {
        let partes: Vec<&str> = l.splitn(3, '\t').collect();
        if partes.len() != 3 {
            continue;
        }
        let p = m.entry(partes[0].to_string()).or_default();
        let v = partes[2];
        match partes[1] {
            "exe" => p.exe = if v.is_empty() { None } else { Some(v.to_string()) },
            "prioridad" => p.prioridad = Prioridad::desde(v),
            "plan" => p.plan_maximo = v == "1",
            "dns" => p.vaciar_dns = v == "1",
            "servicios" => p.pausar_servicios = v == "1",
            "freno" => p.sin_freno = v == "1",
            "ram" => p.liberar_ram = v == "1",
            "args" => p.argumentos = v.to_string(),
            _ => {}
        }
    }
    m
}

pub fn cargar() -> HashMap<String, Perfil> {
    std::fs::read_to_string(ruta()).map(|t| interpretar(&t)).unwrap_or_default()
}

pub fn guardar(perfiles: &HashMap<String, Perfil>) -> Result<(), String> {
    std::fs::write(ruta(), serializar(perfiles)).map_err(|e| e.to_string())
}

// ---------- Ajustes persistentes del .exe (se aplican al guardar el perfil) ----------

fn clave_ifeo(exe: &str) -> String {
    let nombre = nombre_exe(exe);
    format!(r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\{nombre}\PerfOptions")
}

/// Aplica la prioridad y la exención de limitación de energía del .exe del perfil.
pub fn aplicar_persistentes(p: &Perfil, antitrampas: bool) -> Vec<String> {
    let mut log = Vec::new();
    let Some(exe) = &p.exe else {
        return vec!["Elige el ejecutable del juego para aplicar prioridad y limitación de energía.".into()];
    };
    let clave = clave_ifeo(exe);
    if p.prioridad == Prioridad::Normal || antitrampas {
        let _ = ejecutar("reg", &["delete", &clave, "/v", "CpuPriorityClass", "/f"]);
    } else {
        let s = ejecutar("reg", &["add", &clave, "/v", "CpuPriorityClass", "/t", "REG_DWORD", "/d", &p.prioridad.clase().to_string(), "/f"]);
        log.push(if s.ok {
            format!("Prioridad {} guardada para {}.", p.prioridad.nombre(), nombre_exe(exe))
        } else {
            format!("ERROR al guardar la prioridad: {}", s.texto.trim())
        });
    }
    let accion = if p.sin_freno { "disable" } else { "reset" };
    let s = ejecutar("powercfg", &["/powerthrottling", accion, "/path", exe]);
    if !s.ok {
        log.push(format!("ERROR en la limitación de energía: {}", s.texto.trim()));
    }
    log
}

/// Nombre del archivo a partir de una ruta de Windows (separa por \\ y por /).
pub fn nombre_exe(exe: &str) -> String {
    exe.rsplit(['\\', '/']).next().unwrap_or(exe).to_string()
}

// ---------- Sesión de juego ----------

/// Comprueba con tasklist si hay un proceso con ese nombre de .exe.
pub fn en_ejecucion(nombre: &str) -> bool {
    let s = ejecutar("tasklist", &["/FI", &format!("IMAGENAME eq {nombre}"), "/NH"]);
    s.texto.to_lowercase().contains(&nombre.to_lowercase())
}

/// Lanza el juego aplicando el perfil y, si conoce su .exe, espera a que se cierre para deshacer lo temporal.
/// `log` recibe los mensajes para la pestaña Actividad.
pub fn jugar(j: &Juego, p: &Perfil, log: &dyn Fn(String)) {
    if p.vaciar_dns {
        powershell("Clear-DnsClientCache");
        log("Caché DNS vaciada.".into());
    }
    let mut plan_previo = None;
    if p.plan_maximo {
        let actual = motor::extraer_guid(&ejecutar("powercfg", &["/getactivescheme"]).texto);
        if actual.as_deref() != Some(PLAN_ALTO) && ejecutar("powercfg", &["/setactive", PLAN_ALTO]).ok {
            log("Plan de energía: alto rendimiento mientras juegas.".into());
            plan_previo = actual;
        }
    }
    let mut pausados = Vec::new();
    if p.pausar_servicios {
        for (svc, nombre) in SERVICIOS_PAUSA {
            let s = powershell(&format!(
                "$s=Get-Service -Name '{svc}' -ErrorAction SilentlyContinue; if($s -and $s.Status -eq 'Running'){{ Stop-Service -Name '{svc}' -Force -ErrorAction Stop; 'PAUSADO' }}"
            ));
            if s.texto.contains("PAUSADO") {
                pausados.push(svc);
                log(format!("{nombre} en pausa durante la partida."));
            }
        }
    }
    if p.liberar_ram {
        match crate::memoria::liberar(crate::memoria::Modo::Espera) {
            Ok(g) => log(format!("RAM en espera liberada antes de jugar (+{}).", crate::limpieza::tamano(g))),
            Err(e) => log(format!("No se pudo liberar RAM: {e}")),
        }
    }
    if let Err(e) = juegos::lanzar_con_argumentos(j, &p.argumentos) {
        log(format!("ERROR al abrir {}: {e}", j.nombre));
    } else {
        log(format!("Abriendo {}…", j.nombre));
    }
    if plan_previo.is_none() && pausados.is_empty() && !p.liberar_ram {
        return;
    }
    let restaurar = |log: &dyn Fn(String)| {
        if let Some(g) = &plan_previo {
            ejecutar("powercfg", &["/setactive", g]);
            log("Plan de energía restaurado.".into());
        }
        for svc in &pausados {
            powershell(&format!("Start-Service -Name '{svc}' -ErrorAction SilentlyContinue"));
        }
        if !pausados.is_empty() {
            log("Servicios en pausa reanudados.".into());
        }
    };
    let Some(exe) = &p.exe else {
        log("Sin ejecutable elegido: no se puede saber cuándo cierras el juego. Se restaura en 3 horas.".into());
        std::thread::sleep(Duration::from_secs(3 * 3600));
        restaurar(log);
        return;
    };
    let nombre = nombre_exe(exe);
    // Esperar hasta 5 minutos a que arranque (los lanzadores tardan) y luego a que se cierre.
    let inicio = Instant::now();
    while !en_ejecucion(&nombre) {
        if inicio.elapsed() > Duration::from_secs(300) {
            log(format!("{nombre} no llegó a arrancar; se deshacen los cambios."));
            restaurar(log);
            return;
        }
        std::thread::sleep(Duration::from_secs(5));
    }
    log(format!("{nombre} en marcha. Se restaurará todo al cerrarlo."));
    let mut ultima_limpieza: Option<Instant> = None;
    while en_ejecucion(&nombre) {
        std::thread::sleep(Duration::from_secs(5));
        if p.liberar_ram && ultima_limpieza.is_none_or(|t| t.elapsed() > Duration::from_secs(60)) {
            let (libre, total) = crate::memoria::estado();
            if crate::memoria::poca_ram(libre, total, 0.15) {
                ultima_limpieza = Some(Instant::now());
                if let Ok(g) = crate::memoria::liberar(crate::memoria::Modo::Espera) {
                    log(format!("Quedaba poca RAM: liberados {} durante la partida.", crate::limpieza::tamano(g)));
                }
            }
        }
    }
    log(format!("{nombre} cerrado."));
    restaurar(log);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guarda_y_lee_perfiles() {
        let mut m = HashMap::new();
        m.insert(
            "Fortnite".to_string(),
            Perfil {
                exe: Some(r"G:\EpicGames\Fortnite\FortniteClient-Win64-Shipping.exe".into()),
                prioridad: Prioridad::Alta,
                pausar_servicios: true,
                argumentos: "-dx12\tx".into(),
                ..Default::default()
            },
        );
        let leido = interpretar(&serializar(&m));
        let p = &leido["Fortnite"];
        assert_eq!(p.prioridad, Prioridad::Alta);
        assert!(p.pausar_servicios && p.plan_maximo);
        assert_eq!(p.argumentos, "-dx12 x");
        assert_eq!(nombre_exe(p.exe.as_deref().unwrap()), "FortniteClient-Win64-Shipping.exe");
    }

    #[test]
    fn clave_ifeo_por_nombre() {
        assert!(clave_ifeo(r"C:\x\juego.exe").ends_with(r"Image File Execution Options\juego.exe\PerfOptions"));
    }
}
