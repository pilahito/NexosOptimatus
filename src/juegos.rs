//! Lanzador de juegos: detecta Steam, Epic Games y las instancias de Prism Launcher.
//! Solo lanza el juego con el método oficial de cada plataforma; no toca su proceso
//! (los sistemas antitrampas de Fortnite o Rainbow Six no se ven afectados).

use crate::sistema::{ejecutar, powershell};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub enum Plataforma {
    Steam { appid: String },
    Epic { uri: String },
    Prism { exe: PathBuf, instancia: String },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Juego {
    pub nombre: String,
    pub plataforma: Plataforma,
    pub carpeta: Option<PathBuf>,
    /// Ejecutables encontrados en la carpeta, del más grande al más pequeño.
    pub exes: Vec<String>,
    /// Si la carpeta incluye EasyAntiCheat o BattlEye.
    pub antitrampas: bool,
    /// Carátula de Steam o icono real del juego/la instancia instalada.
    pub portada: Option<PathBuf>,
}

impl Juego {
    pub fn etiqueta(&self) -> &'static str {
        match self.plataforma {
            Plataforma::Steam { .. } => "Steam",
            Plataforma::Epic { .. } => "Epic Games",
            Plataforma::Prism { .. } => "Prism Launcher",
        }
    }
}

// ---------- Steam ----------

/// Devuelve los pares "clave" "valor" de un archivo VDF/ACF de Steam (formato de texto).
pub fn pares_vdf(texto: &str) -> Vec<(String, String)> {
    texto
        .lines()
        .filter_map(|l| {
            let partes: Vec<&str> = l.split('"').collect();
            // Línea válida: \t"clave"\t\t"valor" -> ["\t", clave, "\t\t", valor, ""]
            if partes.len() >= 5 { Some((partes[1].to_string(), partes[3].replace("\\\\", "\\"))) } else { None }
        })
        .collect()
}

pub fn steam_raiz() -> Option<PathBuf> {
    let s = powershell("(Get-ItemProperty 'HKCU:\\Software\\Valve\\Steam' -ErrorAction SilentlyContinue).SteamPath");
    let r = s.texto.trim();
    if r.is_empty() { None } else { Some(PathBuf::from(r.replace('/', "\\"))) }
}

fn steam() -> Vec<Juego> {
    let Some(raiz) = steam_raiz() else { return vec![] };
    let mut bibliotecas = vec![raiz.clone()];
    if let Ok(t) = std::fs::read_to_string(raiz.join("steamapps").join("libraryfolders.vdf")) {
        for (k, v) in pares_vdf(&t) {
            if k == "path" {
                bibliotecas.push(PathBuf::from(v));
            }
        }
    }
    // Steam guarda la misma carpeta como "g:/steam" y "G:\\Steam": se comparan normalizadas.
    let mut vistas = std::collections::HashSet::new();
    bibliotecas.retain(|b| vistas.insert(normalizar_ruta(&b.to_string_lossy())));
    let mut juegos = Vec::new();
    for b in bibliotecas {
        let apps = b.join("steamapps");
        let Ok(entradas) = std::fs::read_dir(&apps) else { continue };
        for e in entradas.flatten() {
            let nombre_archivo = e.file_name().to_string_lossy().to_string();
            if !(nombre_archivo.starts_with("appmanifest_") && nombre_archivo.ends_with(".acf")) {
                continue;
            }
            let Ok(t) = std::fs::read_to_string(e.path()) else { continue };
            let pares = pares_vdf(&t);
            let valor = |k: &str| pares.iter().find(|(kk, _)| kk == k).map(|(_, v)| v.clone());
            if let (Some(appid), Some(nombre)) = (valor("appid"), valor("name")) {
                // Las herramientas de Steam (Proton, redistribuibles) no son juegos.
                if nombre.starts_with("Steamworks") || nombre.contains("Redistributable") {
                    continue;
                }
                let carpeta = valor("installdir").map(|d| apps.join("common").join(d));
                juegos.push(Juego { nombre, plataforma: Plataforma::Steam { appid }, carpeta, exes: vec![], antitrampas: false, portada: None });
            }
        }
    }
    juegos
}

// ---------- Epic Games ----------

/// Extrae el valor de texto de una clave en un JSON sencillo ("Clave": "valor").
pub fn valor_json(texto: &str, clave: &str) -> Option<String> {
    let marca = format!("\"{clave}\"");
    let resto = &texto[texto.find(&marca)? + marca.len()..];
    let resto = resto.trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
    let fin = resto.find('"')?;
    Some(resto[..fin].replace("\\\\", "\\"))
}

fn epic() -> Vec<Juego> {
    let base = std::env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".into());
    let dir = Path::new(&base).join("Epic").join("EpicGamesLauncher").join("Data").join("Manifests");
    let Ok(entradas) = std::fs::read_dir(dir) else { return vec![] };
    let mut juegos = Vec::new();
    for e in entradas.flatten() {
        if e.path().extension().and_then(|x| x.to_str()) != Some("item") {
            continue;
        }
        let Ok(t) = std::fs::read_to_string(e.path()) else { continue };
        let (Some(nombre), Some(app), Some(ns), Some(item)) = (
            valor_json(&t, "DisplayName"),
            valor_json(&t, "AppName"),
            valor_json(&t, "CatalogNamespace"),
            valor_json(&t, "CatalogItemId"),
        ) else {
            continue;
        };
        // Los DLC y contenidos adicionales comparten carpeta con el juego principal.
        if t.contains("\"bIsApplication\": false") {
            continue;
        }
        let uri = format!("com.epicgames.launcher://apps/{ns}%3A{item}%3A{app}?action=launch&silent=true");
        let carpeta = valor_json(&t, "InstallLocation").map(PathBuf::from);
        let portada = carpeta.as_deref().and_then(|base| {
            let lanzamiento = valor_json(&t, "LaunchExecutable")?;
            let exe = crate::iconos::exe_del_manifiesto(base, &lanzamiento)?;
            crate::iconos::png_del_exe(&exe, &cache_portadas())
        });
        juegos.push(Juego { nombre, plataforma: Plataforma::Epic { uri }, carpeta, exes: vec![], antitrampas: false, portada });
    }
    juegos
}

// ---------- Prism Launcher ----------

fn prism() -> Vec<Juego> {
    let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
    let appdata = std::env::var("APPDATA").unwrap_or_default();
    let ejecutables = [PathBuf::from(r"G:\PrismLauncher\prismlauncher.exe"), Path::new(&local).join(r"Programs\PrismLauncher\prismlauncher.exe")];
    let Some(exe) = ejecutables.into_iter().find(|p| p.exists()) else { return vec![] };
    let mut juegos = Vec::new();
    for dir in [PathBuf::from(r"G:\PrismLauncher\instances"), Path::new(&appdata).join(r"PrismLauncher\instances")] {
        let Ok(entradas) = std::fs::read_dir(&dir) else { continue };
        for e in entradas.flatten() {
            let carpeta = e.path();
            let instancia = e.file_name().to_string_lossy().to_string();
            let Some(cfg) = config_instancia(&carpeta, &instancia) else { continue };
            if juegos.iter().any(|j: &Juego| matches!(&j.plataforma, Plataforma::Prism { instancia: i, .. } if i.eq_ignore_ascii_case(&instancia))) {
                continue;
            }
            let portada = portada_prism(&carpeta, &cfg)
                .or_else(|| crate::iconos::png_del_exe(&exe, &cache_portadas()));
            juegos.push(Juego {
                nombre: format!("Minecraft · {instancia}"),
                plataforma: Plataforma::Prism { exe: exe.clone(), instancia },
                carpeta: Some(carpeta),
                exes: vec![],
                antitrampas: false,
                portada,
            });
        }
    }
    juegos
}

fn config_instancia(carpeta: &Path, nombre: &str) -> Option<String> {
    if nombre.starts_with(['.', '_']) { return None; }
    std::fs::read_to_string(carpeta.join("instance.cfg")).ok()
}

fn portada_prism(carpeta: &Path, cfg: &str) -> Option<PathBuf> {
    let png_valido = |r: &PathBuf| {
        use std::io::Read;
        let mut firma = [0; 8];
        std::fs::File::open(r).and_then(|mut f| f.read_exact(&mut firma)).is_ok()
            && firma == [137, 80, 78, 71, 13, 10, 26, 10]
    };
    if let Some((base, key)) = carpeta.parent().and_then(Path::parent).zip(
        cfg.lines().find_map(|s| s.trim().strip_prefix("iconKey=")).filter(|k| {
            !k.is_empty() && k.len() < 150 && k.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '-'))
        })
    ) {
        let propia = base.join("icons").join(format!("{key}.png"));
        if png_valido(&propia) { return Some(propia); }
    }
    // Prism ya genera este PNG con el icono efectivo (también los integrados y WebP).
    ["minecraft/icon.png", ".minecraft/icon.png", "icon.png"].into_iter()
        .map(|nombre| carpeta.join(nombre)).find(png_valido)
}

/// Ruta en minúsculas, con \\ y sin barra final, para comparar.
pub fn normalizar_ruta(r: &str) -> String {
    r.replace('/', "\\").trim_end_matches('\\').to_lowercase()
}

pub fn detectar() -> Vec<Juego> {
    let mut v = steam();
    v.extend(epic());
    v.extend(prism());
    let mut vistos = std::collections::HashSet::new();
    v.retain(|j| vistos.insert(j.nombre.to_lowercase()));
    for j in &mut v {
        if let (Some(c), false) = (&j.carpeta, matches!(j.plataforma, Plataforma::Prism { .. })) {
            let (exes, ac) = analizar_carpeta(c);
            j.exes = exes;
            j.antitrampas = ac;
        }
        if let Plataforma::Steam { appid } = &j.plataforma {
            j.portada = portada_steam(appid);
        }
    }
    v.sort_by_key(|j| j.nombre.to_lowercase());
    v
}

/// Ejecutables que no son el juego (desinstaladores, reportadores de errores, instaladores…).
const NO_JUEGO: [&str; 10] = ["unins", "crash", "redist", "setup", "vc_", "dxsetup", "dotnet", "easyanticheat", "battleye", "report"];

/// Busca .exe hasta 5 niveles de profundidad y detecta carpetas de antitrampas.
pub fn analizar_carpeta(raiz: &Path) -> (Vec<String>, bool) {
    let mut exes: Vec<(u64, String)> = Vec::new();
    let mut antitrampas = false;
    let mut pila = vec![(raiz.to_path_buf(), 0usize)];
    while let Some((dir, nivel)) = pila.pop() {
        let Ok(entradas) = std::fs::read_dir(&dir) else { continue };
        for e in entradas.flatten() {
            let ruta = e.path();
            let nombre = e.file_name().to_string_lossy().to_lowercase();
            let Ok(meta) = std::fs::symlink_metadata(&ruta) else { continue };
            if meta.is_dir() && !meta.file_type().is_symlink() {
                if nombre.contains("easyanticheat") || nombre.contains("battleye") {
                    antitrampas = true;
                }
                if nivel < 5 {
                    pila.push((ruta, nivel + 1));
                }
            } else if nombre.ends_with(".exe") && !NO_JUEGO.iter().any(|n| nombre.contains(n)) {
                exes.push((meta.len(), ruta.to_string_lossy().to_string()));
            }
        }
    }
    exes.sort_by_key(|e| std::cmp::Reverse(e.0));
    (exes.into_iter().take(8).map(|(_, r)| r).collect(), antitrampas)
}

fn cache_portadas() -> PathBuf {
    crate::motor::ruta_diario().with_file_name("portadas")
}

/// Carátula vertical de Steam, descargada una vez a la caché local.
fn portada_steam(appid: &str) -> Option<PathBuf> {
    let dir = cache_portadas();
    let _ = std::fs::create_dir_all(&dir);
    let destino = dir.join(format!("{appid}.jpg"));
    if destino.exists() {
        return Some(destino);
    }
    let url = format!("https://cdn.cloudflare.steamstatic.com/steam/apps/{appid}/library_600x900.jpg");
    let s = powershell(&format!(
        "Invoke-WebRequest -Uri '{url}' -OutFile '{}' -UseBasicParsing -TimeoutSec 10",
        destino.to_string_lossy()
    ));
    if s.ok && destino.exists() { Some(destino) } else { None }
}

pub fn lanzar_con_argumentos(j: &Juego, argumentos: &str) -> Result<(), String> {
    let args = argumentos.trim();
    let s = match &j.plataforma {
        // Con argumentos se usa steam.exe -applaunch (documentado por Valve); sin ellos, el enlace steam://.
        Plataforma::Steam { appid } if !args.is_empty() => {
            let raiz = steam_raiz().ok_or("No se encontró Steam")?;
            let exe = raiz.join("steam.exe");
            let mut v = vec!["-applaunch", appid.as_str()];
            v.extend(args.split_whitespace());
            let s = ejecutar(&exe.to_string_lossy(), &v);
            return if s.ok { Ok(()) } else { Err(s.texto.trim().to_string()) };
        }
        Plataforma::Steam { appid } => powershell(&format!("Start-Process 'steam://rungameid/{appid}'")),
        Plataforma::Epic { uri } => powershell(&format!("Start-Process '{}'", uri.replace('\'', "''"))),
        Plataforma::Prism { exe, instancia } => {
            ejecutar(&exe.to_string_lossy(), &["--launch", instancia]);
            return Ok(()); // Prism sigue abierto; no esperamos a que termine.
        }
    };
    if s.ok { Ok(()) } else { Err(s.texto.trim().to_string()) }
}

pub fn abrir_carpeta(j: &Juego) {
    if let Some(c) = &j.carpeta {
        let _ = ejecutar("explorer", &[&c.to_string_lossy()]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conserva_el_icono_generado_de_prism_y_descarta_instancias_temporales() {
        let base = std::env::temp_dir().join(format!("nexos-prism-test-{}", std::process::id()));
        let carpeta = base.join("instances").join("Vanilla");
        std::fs::create_dir_all(carpeta.join("minecraft")).unwrap();
        std::fs::write(carpeta.join("instance.cfg"), "iconKey=default\n").unwrap();
        let icono = carpeta.join("minecraft/icon.png");
        image::save_buffer(&icono, &[0, 0, 255, 255], 1, 1, image::ColorType::Rgba8).unwrap();
        let cfg = config_instancia(&carpeta, "Vanilla").unwrap();
        assert_eq!(portada_prism(&carpeta, &cfg), Some(icono));
        assert!(config_instancia(&carpeta, ".tmp").is_none());
        assert!(config_instancia(&carpeta, "_temporal").is_none());
        let _ = std::fs::remove_dir_all(base);
    }

    #[test]
    fn lee_acf_de_steam() {
        let t = "\"AppState\"\n{\n\t\"appid\"\t\t\"359550\"\n\t\"name\"\t\t\"Tom Clancy's Rainbow Six Siege\"\n\t\"installdir\"\t\t\"Tom Clancy's Rainbow Six Siege\"\n}";
        let p = pares_vdf(t);
        assert!(p.contains(&("appid".into(), "359550".into())));
        assert!(p.contains(&("name".into(), "Tom Clancy's Rainbow Six Siege".into())));
    }

    #[test]
    fn rutas_de_bibliotecas() {
        let t = "\"libraryfolders\"\n{\n\t\"0\"\n\t{\n\t\t\"path\"\t\t\"D:\\\\SteamLibrary\"\n\t}\n}";
        assert_eq!(pares_vdf(t), vec![("path".into(), "D:\\SteamLibrary".into())]);
    }

    #[test]
    fn rutas_equivalentes() {
        assert_eq!(normalizar_ruta("g:/steam/"), normalizar_ruta(r"G:\Steam"));
    }

    #[test]
    fn lee_manifiesto_de_epic() {
        let t = "{\n\t\"DisplayName\": \"Fortnite\",\n\t\"AppName\": \"Fortnite\",\n\t\"InstallLocation\": \"G:\\\\Epic Games\\\\Fortnite\"\n}";
        assert_eq!(valor_json(t, "DisplayName").as_deref(), Some("Fortnite"));
        assert_eq!(valor_json(t, "InstallLocation").as_deref(), Some("G:\\Epic Games\\Fortnite"));
        assert_eq!(valor_json(t, "Nada"), None);
    }
}
