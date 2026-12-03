//! Medición de FPS con PresentMon (Intel, licencia MIT, assets/presentmon).
//!
//! PresentMon lee los eventos de Windows (ETW) que el sistema emite cada vez que un programa
//! presenta un fotograma: no se inyecta en el juego ni lee su memoria, así que es compatible
//! con juegos con antitrampas (EasyAntiCheat, BattlEye). Necesita permisos de administrador
//! o pertenecer al grupo «Performance Log Users».

use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Versión incluida (para el crédito y para saber cuándo actualizar).
pub const VERSION_PRESENTMON: &str = "2.3.1";
const BIN: &[u8] = include_bytes!("../assets/presentmon/PresentMon.exe");
/// Nombre de la sesión ETW propia: así no choca con otra PresentMon abierta.
const SESION: &str = "NexosOptimatusFPS";

/// Copia PresentMon a %LOCALAPPDATA%\TitanOptimizer\herramientas la primera vez (o si cambió).
pub fn preparar() -> Result<PathBuf, String> {
    let dir = crate::motor::ruta_diario().with_file_name("herramientas");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let ruta = dir.join(format!("PresentMon-{VERSION_PRESENTMON}.exe"));
    let igual = std::fs::read(&ruta).map(|b| b == BIN).unwrap_or(false);
    if !igual {
        std::fs::write(&ruta, BIN).map_err(|e| format!("No se pudo preparar PresentMon: {e}"))?;
    }
    Ok(ruta)
}

/// Argumentos de PresentMon para un ejecutable. `segundos` = prueba con duración fija.
pub fn argumentos(exe: &str, segundos: Option<u32>) -> Vec<String> {
    let mut a: Vec<String> = ["--process_name", exe, "--output_stdout", "--no_console_stats", "--no_track_input", "--session_name", SESION, "--stop_existing_session"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    if let Some(s) = segundos {
        a.extend(["--timed".to_string(), s.to_string(), "--terminate_after_timed".to_string()]);
    }
    a
}

/// Posición de la columna con el tiempo entre fotogramas (ms) en la cabecera del CSV.
pub fn columna_tiempo(cabecera: &str) -> Option<usize> {
    let cols: Vec<&str> = cabecera.split(',').map(str::trim).collect();
    ["MsBetweenPresents", "msBetweenPresents", "FrameTime"].iter().find_map(|n| cols.iter().position(|c| c == n))
}

/// Tiempo de fotograma de una fila del CSV, si es un número válido.
pub fn tiempo_de_fila(fila: &str, col: usize) -> Option<f32> {
    let v: f32 = fila.split(',').nth(col)?.trim().parse().ok()?;
    (v > 0.0 && v < 5000.0).then_some(v)
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Resumen {
    pub fotogramas: usize,
    pub segundos: f32,
    pub media: f32,
    /// FPS medios del 1 % de fotogramas más lentos (refleja los tirones).
    pub bajo_1: f32,
    /// Igual con el 0,1 %.
    pub bajo_01: f32,
    /// None para mediciones antiguas, que no guardaban los fotogramas individuales.
    pub detalle: Option<Detalle>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Detalle {
    pub min_fps: f32,
    pub max_fps: f32,
    pub tiempo_60: f32,
    pub tiempo_120: f32,
}

/// Tiempo medio de la fracción `p` de fotogramas más lentos (al menos uno). `ordenados` va de menor a mayor.
fn peores(ordenados: &[f32], p: f32) -> f32 {
    if ordenados.is_empty() {
        return 0.0;
    }
    let k = ((ordenados.len() as f32 * p).ceil() as usize).clamp(1, ordenados.len());
    ordenados[ordenados.len() - k..].iter().sum::<f32>() / k as f32
}

/// Resumen de una lista de tiempos de fotograma en ms.
pub fn resumir(tiempos: &[f32]) -> Resumen {
    if tiempos.is_empty() {
        return Resumen::default();
    }
    let total: f32 = tiempos.iter().sum();
    let tiempo_sobre = |umbral: f32| {
        let limite_ms = 1000.0 / umbral;
        100.0 * tiempos.iter().filter(|&&ms| ms <= limite_ms).sum::<f32>() / total
    };
    let mut o = tiempos.to_vec();
    o.sort_by(|a, b| a.total_cmp(b));
    let fps = |ms: f32| if ms > 0.0 { 1000.0 / ms } else { 0.0 };
    Resumen {
        fotogramas: tiempos.len(),
        segundos: total / 1000.0,
        media: fps(total / tiempos.len() as f32),
        bajo_1: fps(peores(&o, 0.01)),
        bajo_01: fps(peores(&o, 0.001)),
        detalle: Some(Detalle {
            min_fps: fps(o[o.len() - 1]),
            max_fps: fps(o[0]),
            tiempo_60: tiempo_sobre(60.0),
            tiempo_120: tiempo_sobre(120.0),
        }),
    }
}

/// FPS del último segundo (los fotogramas más recientes que suman 1000 ms).
pub fn fps_actual(tiempos: &[f32]) -> Option<f32> {
    let mut suma = 0.0;
    let mut n = 0;
    for t in tiempos.iter().rev() {
        suma += t;
        n += 1;
        if suma >= 1000.0 {
            break;
        }
    }
    (suma >= 250.0).then(|| n as f32 * 1000.0 / suma)
}

/// Lo que va llegando del hilo lector.
pub enum Evento {
    Tiempos(Vec<f32>),
    Fin(Result<(), String>),
}

/// Medición en curso. Al soltarla se detiene PresentMon.
pub struct Medicion {
    hijo: Arc<Mutex<Option<Child>>>,
    pub exe: String,
    pub juego: String,
    pub prueba: Option<u32>,
    pub inicio: Instant,
    pub tiempos: Vec<f32>,
    /// FPS por segundo para la gráfica.
    pub historia: Vec<f32>,
    ultimo_punto: Instant,
    pub terminada: Option<Result<(), String>>,
}

impl Medicion {
    /// Arranca PresentMon y un hilo que lee su CSV y manda los tiempos cada 200 ms.
    pub fn iniciar(juego: &str, exe: &str, prueba: Option<u32>, enviar: impl Fn(Evento) + Send + 'static) -> Result<Medicion, String> {
        let ruta = preparar()?;
        let mut cmd = Command::new(&ruta);
        cmd.args(argumentos(exe, prueba)).stdout(Stdio::piped()).stderr(Stdio::piped()).stdin(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        let mut hijo = cmd.spawn().map_err(|e| format!("No se pudo abrir PresentMon: {e}"))?;
        let salida = hijo.stdout.take().ok_or("PresentMon no da salida")?;
        let errores = hijo.stderr.take();
        let hijo = Arc::new(Mutex::new(Some(hijo)));
        let hijo2 = hijo.clone();
        std::thread::spawn(move || {
            let mut col = None;
            let mut lote = Vec::new();
            let mut ultimo = Instant::now();
            for linea in BufReader::new(salida).lines().map_while(Result::ok) {
                match col {
                    None => col = columna_tiempo(&linea),
                    Some(c) => {
                        if let Some(t) = tiempo_de_fila(&linea, c) {
                            lote.push(t);
                        }
                    }
                }
                if !lote.is_empty() && ultimo.elapsed() >= Duration::from_millis(200) {
                    enviar(Evento::Tiempos(std::mem::take(&mut lote)));
                    ultimo = Instant::now();
                }
            }
            if !lote.is_empty() {
                enviar(Evento::Tiempos(lote));
            }
            let mut texto_error = String::new();
            if let Some(e) = errores {
                for l in BufReader::new(e).lines().map_while(Result::ok).take(5) {
                    texto_error.push_str(l.trim());
                    texto_error.push(' ');
                }
            }
            let estado = hijo2.lock().ok().and_then(|mut h| h.as_mut().and_then(|c| c.wait().ok()));
            let r = match (col, estado) {
                (Some(_), _) => Ok(()),
                (None, Some(s)) if s.success() => Ok(()),
                (None, _) if texto_error.to_lowercase().contains("access denied") => {
                    Err("PresentMon no tiene permiso: abre NexosOptimatus como administrador.".to_string())
                }
                (None, _) if !texto_error.trim().is_empty() => Err(format!("PresentMon: {}", texto_error.trim())),
                (None, _) => Ok(()),
            };
            enviar(Evento::Fin(r));
        });
        Ok(Medicion {
            hijo,
            exe: exe.to_string(),
            juego: juego.to_string(),
            prueba,
            inicio: Instant::now(),
            tiempos: Vec::new(),
            historia: Vec::new(),
            ultimo_punto: Instant::now(),
            terminada: None,
        })
    }

    pub fn recibir(&mut self, ev: Evento) {
        match ev {
            Evento::Tiempos(t) => {
                self.tiempos.extend(t);
                if self.ultimo_punto.elapsed() >= Duration::from_secs(1) {
                    if let Some(f) = fps_actual(&self.tiempos) {
                        self.historia.push(f);
                        if self.historia.len() > 300 {
                            self.historia.remove(0);
                        }
                    }
                    self.ultimo_punto = Instant::now();
                }
                // Sin prueba fija solo hace falta lo reciente (10 min a 1000 FPS como mucho).
                if self.prueba.is_none() && self.tiempos.len() > 600_000 {
                    self.tiempos.drain(..100_000);
                }
            }
            Evento::Fin(r) => self.terminada = Some(r),
        }
    }

    pub fn detener(&self) {
        if let Ok(mut h) = self.hijo.lock() {
            if let Some(c) = h.as_mut() {
                let _ = c.kill();
            }
            *h = None;
        }
        // Cierra la sesión ETW por si quedó abierta tras matar el proceso.
        if let Ok(ruta) = preparar() {
            let mut cmd = Command::new(ruta);
            cmd.args(["--session_name", SESION, "--terminate_existing_session"]).stdout(Stdio::null()).stderr(Stdio::null());
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                cmd.creation_flags(0x0800_0000);
            }
            let _ = cmd.spawn();
        }
    }
}

impl Drop for Medicion {
    fn drop(&mut self) {
        if self.terminada.is_none() {
            self.detener();
        }
    }
}

// ---------- Historial de pruebas ----------

#[derive(Clone, Debug, PartialEq)]
pub struct Prueba {
    pub fecha: String,
    pub juego: String,
    pub resumen: Resumen,
}

fn ruta_historial() -> PathBuf {
    crate::motor::ruta_diario().with_file_name("fps.txt")
}

pub fn linea_prueba(p: &Prueba) -> String {
    let r = &p.resumen;
    let mut linea = format!("{}\t{}\t{:.0}\t{:.1}\t{:.1}\t{:.1}\t{}", p.fecha, p.juego.replace('\t', " "), r.segundos, r.media, r.bajo_1, r.bajo_01, r.fotogramas);
    if let Some(d) = r.detalle {
        linea.push_str(&format!("\t{}\t{}\t{}\t{}", d.min_fps, d.max_fps, d.tiempo_60, d.tiempo_120));
    }
    linea
}

pub fn leer_prueba(l: &str) -> Option<Prueba> {
    let c: Vec<&str> = l.split('\t').collect();
    if c.len() < 7 {
        return None;
    }
    let detalle = (|| {
        let valor = |i: usize| {
            let v: f32 = c.get(i)?.parse().ok()?;
            (v.is_finite() && v >= 0.0).then_some(v)
        };
        let d = Detalle {
            min_fps: valor(7)?,
            max_fps: valor(8)?,
            tiempo_60: valor(9)?,
            tiempo_120: valor(10)?,
        };
        (d.min_fps <= d.max_fps && d.tiempo_120 <= d.tiempo_60 && d.tiempo_60 <= 100.0).then_some(d)
    })();
    Some(Prueba {
        fecha: c[0].to_string(),
        juego: c[1].to_string(),
        resumen: Resumen { segundos: c[2].parse().ok()?, media: c[3].parse().ok()?, bajo_1: c[4].parse().ok()?, bajo_01: c[5].parse().ok()?, fotogramas: c[6].parse().ok()?, detalle },
    })
}

pub fn guardar_prueba(p: &Prueba) {
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(ruta_historial()) {
        let _ = writeln!(f, "{}", linea_prueba(p));
    }
}

/// Pruebas guardadas de un juego, de la más reciente a la más antigua.
pub fn pruebas_de(juego: &str) -> Vec<Prueba> {
    let t = std::fs::read_to_string(ruta_historial()).unwrap_or_default();
    let mut v: Vec<Prueba> = t.lines().filter_map(leer_prueba).filter(|p| p.juego == juego).collect();
    v.reverse();
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lee_la_columna_correcta() {
        let cab = "Application,ProcessID,SwapChainAddress,PresentRuntime,SyncInterval,PresentFlags,AllowsTearing,PresentMode,CPUStartTime,MsBetweenPresents,MsInPresentAPI";
        let c = columna_tiempo(cab).unwrap();
        assert_eq!(c, 9);
        assert_eq!(tiempo_de_fila("Fortnite.exe,123,0x1,DXGI,0,0,1,Hardware: Independent Flip,1.0,6.944,0.1", c), Some(6.944));
        assert_eq!(tiempo_de_fila("a,b,c,d,e,f,g,h,i,NA,j", c), None);
        assert_eq!(columna_tiempo("Application,ProcessID"), None);
    }

    #[test]
    fn calcula_media_y_bajos() {
        // 99 fotogramas a 10 ms (100 FPS) y uno de 50 ms (tirón).
        let mut t = vec![10.0; 99];
        t.push(50.0);
        let r = resumir(&t);
        assert_eq!(r.fotogramas, 100);
        assert!((r.segundos - 1.04).abs() < 0.001);
        assert!((r.media - 96.15).abs() < 0.1);
        assert!((r.bajo_1 - 20.0).abs() < 0.01, "el 1 % bajo refleja el tirón: {}", r.bajo_1);
        assert_eq!(resumir(&[]), Resumen::default());
    }

    #[test]
    fn detalle_mide_tiempo_no_porcentaje_de_fotogramas() {
        let d = resumir(&[5.0, 10.0, 25.0]).detalle.unwrap();
        assert_eq!(d.min_fps, 40.0);
        assert_eq!(d.max_fps, 200.0);
        assert_eq!(d.tiempo_60, 37.5);
        assert_eq!(d.tiempo_120, 12.5);
        let d60 = resumir(&[1000.0 / 60.0]).detalle.unwrap();
        assert_eq!(d60.tiempo_60, 100.0);
        assert_eq!(d60.tiempo_120, 0.0);
    }

    #[test]
    fn fps_del_ultimo_segundo() {
        let t = vec![5.0; 400]; // 200 FPS
        assert!((fps_actual(&t).unwrap() - 200.0).abs() < 0.5);
        assert_eq!(fps_actual(&[10.0, 10.0]), None);
    }

    #[test]
    fn argumentos_de_prueba() {
        let a = argumentos("FortniteClient-Win64-Shipping.exe", Some(60));
        assert!(a.windows(2).any(|w| w == ["--process_name", "FortniteClient-Win64-Shipping.exe"]));
        assert!(a.windows(2).any(|w| w == ["--timed", "60"]));
        assert!(a.contains(&"--terminate_after_timed".to_string()));
        assert!(!argumentos("x.exe", None).contains(&"--timed".to_string()));
    }

    #[test]
    fn historial_ida_y_vuelta() {
        let p = Prueba { fecha: "2026-12-03 15:00".into(), juego: "Fortnite".into(), resumen: Resumen { fotogramas: 9000, segundos: 60.0, media: 150.0, bajo_1: 98.5, bajo_01: 61.2, detalle: Some(Detalle { min_fps: 45.0, max_fps: 220.0, tiempo_60: 96.0, tiempo_120: 72.2 }) } };
        assert_eq!(leer_prueba(&linea_prueba(&p)), Some(p));
        let antigua = leer_prueba("2026-12-03 15:00\tFortnite\t60\t150\t98.5\t61.2\t9000").unwrap();
        assert_eq!(antigua.resumen.media, 150.0);
        assert!(antigua.resumen.detalle.is_none());
        let truncada = format!("{}\t123", linea_prueba(&antigua));
        assert_eq!(leer_prueba(&truncada), Some(antigua));
        assert_eq!(leer_prueba("basura"), None);
    }

    #[test]
    fn presentmon_va_incluido() {
        assert!(BIN.len() > 100_000 && &BIN[..2] == b"MZ");
    }
}
