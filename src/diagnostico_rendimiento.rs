//! Diagnóstico local bajo demanda: no modifica Windows ni genera descargas.
use std::collections::BTreeMap;

const SCRIPT: &str = include_str!("diagnostico_rendimiento.ps1");
#[derive(Debug, Default)]
pub(crate) struct Informe {
    pub cpu: Vec<f64>,
    pub ram_kib: Option<(f64, f64)>,
    pub procesos: Vec<Proceso>,
    pub disco: Vec<(f64, f64)>,
    pub rutas: Option<Ruta>,
    pub adaptadores: Vec<Adaptador>,
    pub ping: Vec<Option<f64>>,
    pub avisos: Vec<String>,
}

#[derive(Debug)]
pub(crate) struct Proceso {
    pub nombre: String,
    pub cpu: f64,
    pub ram_bytes: f64,
}

#[derive(Debug)]
pub(crate) struct Ruta {
    pub tipo: String,
    pub interfaz: String,
    pub puerta: String,
    pub enlace: String,
}

#[derive(Debug)]
pub(crate) struct Adaptador {
    pub interfaz: String,
    pub rx_mbps: f64,
    pub tx_mbps: f64,
    pub errores_rx: u64,
    pub errores_tx: u64,
}

fn numero(s: &str) -> Option<f64> {
    s.parse::<f64>().ok().filter(|n| n.is_finite() && *n >= 0.0)
}

fn parsear(datos: &str) -> Result<Informe, String> {
    let mut informe = Informe::default();
    let mut grupos = BTreeMap::<String, (f64, f64)>::new();
    let mut muestras = 0u32;
    for linea in datos.lines() {
        let c: Vec<_> = linea.split('\t').collect();
        match c.as_slice() {
            ["M", total, libre] => {
                informe.ram_kib = numero(total).zip(numero(libre)).filter(|(t, l)| *t > 0.0 && l <= t);
            }
            ["C", valor] => {
                if let Some(n) = numero(valor).filter(|n| *n <= 100.0) { informe.cpu.push(n); }
            }
            ["P", nombre, cpu, ram] if !nombre.is_empty() => {
                if let Some((cpu, ram)) = numero(cpu).zip(numero(ram)) {
                    let g = grupos.entry(nombre.to_lowercase()).or_default();
                    g.0 += cpu;
                    g.1 += ram;
                }
            }
            ["S", valor] => { muestras = valor.parse::<u32>().ok().filter(|n| *n <= 3).unwrap_or(0); }
            ["D", lectura, escritura] => {
                if let Some(n) = numero(lectura).zip(numero(escritura)) { informe.disco.push(n); }
            }
            ["N", interfaz, rx, tx, erx, etx] => {
                if let (Some((rx_mbps, tx_mbps)), Ok(errores_rx), Ok(errores_tx)) =
                    (numero(rx).zip(numero(tx)), erx.parse(), etx.parse())
                {
                    informe.adaptadores.push(Adaptador { interfaz: (*interfaz).into(), rx_mbps, tx_mbps, errores_rx, errores_tx });
                }
            }
            ["R", tipo, interfaz, puerta, enlace] => {
                informe.rutas = Some(Ruta { tipo: (*tipo).into(), interfaz: (*interfaz).into(), puerta: (*puerta).into(), enlace: (*enlace).into() });
            }
            ["G", n] if *n == "-" => informe.ping.push(None),
            ["G", n] => { if let Some(n) = numero(n) { informe.ping.push(Some(n)); } }
            ["W", aviso] => informe.avisos.push((*aviso).into()),
            _ => {}
        }
    }
    if muestras > 0 {
        let n = f64::from(muestras);
        informe.procesos = grupos.into_iter().map(|(nombre, (cpu, ram))| Proceso {
            nombre, cpu: (cpu / n).min(100.0), ram_bytes: ram / n,
        }).collect();
        informe.procesos.sort_by(|a, b| b.cpu.total_cmp(&a.cpu).then_with(|| a.nombre.cmp(&b.nombre)));
    }
    if informe.cpu.is_empty() && informe.ram_kib.is_none() && informe.rutas.is_none()
        && informe.disco.is_empty() && informe.adaptadores.is_empty() && informe.procesos.is_empty()
    {
        Err("Windows no devolvió datos de diagnóstico.".into())
    } else {
        Ok(informe)
    }
}

pub(crate) fn recoger() -> Result<Informe, String> {
    use std::{io::Read, path::PathBuf, process::{Command, Stdio}, time::{Duration, Instant}};
    let raiz = std::env::var_os("SystemRoot").ok_or("No se encontró el directorio de Windows.")?;
    let exe = PathBuf::from(raiz).join("System32").join("WindowsPowerShell").join("v1.0").join("powershell.exe");
    let mut cmd = Command::new(exe);
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT])
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let mut hijo = cmd.spawn().map_err(|e| format!("No se pudo iniciar el diagnóstico: {e}"))?;
    let salida = hijo.stdout.take().ok_or("No se pudo leer el diagnóstico.")?;
    let lector = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        salida.take(1024 * 1024).read_to_end(&mut bytes).map(|_| bytes)
    });
    let inicio = Instant::now();
    let estado = loop {
        match hijo.try_wait() {
            Ok(Some(estado)) => break estado,
            Ok(None) if inicio.elapsed() < Duration::from_secs(40) => std::thread::sleep(Duration::from_millis(50)),
            _ => {
                let _ = hijo.kill();
                let _ = hijo.wait();
                let _ = lector.join();
                return Err("El diagnóstico no pudo completarse. Puedes volver a medir sin cambiar ajustes.".into());
            }
        }
    };
    let bytes = lector.join().map_err(|_| "No se pudo leer el diagnóstico.")?
        .map_err(|_| "No se pudo leer el diagnóstico.")?;
    let mut informe = parsear(&String::from_utf8_lossy(&bytes))?;
    if !estado.success() {
        informe.avisos.push("Windows interrumpió la medición. Solo se muestran datos parciales.".into());
    }
    Ok(informe)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn agrupa_muestras_y_distingue_ping_perdido_de_cero() {
        let i = parsear("M\t32000\t12000\nC\t40\nP\tDiscord\t5\t100\nP\tdiscord\t8\t200\nS\t2\nD\t100\t200\nR\tWi-Fi\tWi-Fi\t192.0.2.1\t1 Gbps\nN\tWi-Fi\t12.5\t1\t0\t1\nG\t0\nG\t-\n").unwrap();
        assert_eq!(i.procesos[0].cpu, 6.5);
        assert_eq!(i.procesos[0].ram_bytes, 150.0);
        assert_eq!(i.ping, [Some(0.0), None]);
        assert_eq!(i.adaptadores[0].errores_tx, 1);
        assert_eq!(i.rutas.unwrap().tipo, "Wi-Fi");
    }
    #[test]
    fn datos_ausentes_no_parecen_ceros() {
        assert!(parsear("C\tNaN\nD\t?\t0\nM\t0\t0\n").is_err());
        let i = parsear("C\t0\nW\tSin datos de ruta\n").unwrap();
        assert!(i.procesos.is_empty());
        assert!(i.rutas.is_none());
        assert_eq!(i.cpu, [0.0]);
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "Prueba de integración con los contadores de un Windows real."]
    fn mide_windows_sin_cambiar_ajustes() {
        let i = recoger().unwrap();
        assert!(i.ram_kib.is_some());
        assert!(!i.cpu.is_empty());
        assert!(!i.procesos.is_empty());
        assert!(!i.disco.is_empty());
        println!("CPU: {:?}; procesos: {}; contadores de adaptador: {}; ruta: {:?}; avisos: {:?}",
            i.cpu, i.procesos.len(), i.adaptadores.len(), i.rutas.as_ref().map(|r| &r.tipo), i.avisos);
    }
}
