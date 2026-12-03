//! Monitor en vivo de CPU, RAM, disco C: y GPU NVIDIA (si existe nvidia-smi).
//! Usa un único proceso de PowerShell que escribe una línea cada 2 segundos.

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::Sender;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Muestra {
    pub cpu: f32,
    pub ram_total_gb: f32,
    pub ram_libre_gb: f32,
    pub disco_usado_gb: f32,
    pub disco_libre_gb: f32,
    /// Temperatura y uso de la GPU (solo NVIDIA).
    pub gpu_temp: Option<f32>,
    pub gpu_uso: Option<f32>,
    /// VRAM dedicada (usada, total) en MiB, si NVIDIA informa un par válido.
    pub gpu_vram_mib: Option<(u32, u32)>,
}

impl Muestra {
    pub fn ram_pct(&self) -> f32 {
        if self.ram_total_gb <= 0.0 { 0.0 } else { (1.0 - self.ram_libre_gb / self.ram_total_gb) * 100.0 }
    }
    pub fn disco_pct(&self) -> f32 {
        let t = self.disco_usado_gb + self.disco_libre_gb;
        if t <= 0.0 { 0.0 } else { self.disco_usado_gb / t * 100.0 }
    }
}

const SCRIPT: &str = "$nv = [bool](Get-Command nvidia-smi -ErrorAction SilentlyContinue); while($true){\
$c=(Get-CimInstance Win32_Processor | Measure-Object LoadPercentage -Average).Average;\
$o=Get-CimInstance Win32_OperatingSystem; $d=Get-PSDrive C; $g='|';\
if($nv){ $g='|' + ((nvidia-smi --query-gpu=temperature.gpu,utilization.gpu,memory.used,memory.total --format=csv,noheader,nounits | Select-Object -First 1) -replace ', ','|') }\
[Console]::Out.WriteLine('M=' + $c + '|' + $o.TotalVisibleMemorySize + '|' + $o.FreePhysicalMemory + '|' + $d.Used + '|' + $d.Free + '|' + $g);\
[Console]::Out.Flush(); Start-Sleep -Seconds 2 }";

/// "M=cpu|ramKB|libreKB|usadoBytes|libreBytes||temp|uso|vramUsadaMiB|vramTotalMiB" (GPU opcional).
pub fn parsear(l: &str) -> Option<Muestra> {
    let campos: Vec<&str> = l.strip_prefix("M=")?.split('|').collect();
    if campos.len() < 5 {
        return None;
    }
    let num = |s: &str| s.trim().replace(',', ".").parse::<f64>().ok();
    let v: Vec<f64> = campos[..5].iter().map(|x| num(x).unwrap_or(0.0)).collect();
    let opc = |i: usize| campos.get(i).and_then(|x| num(x)).map(|x| x as f32);
    let mib = |i: usize| campos.get(i).and_then(|x| x.trim().parse::<u32>().ok());
    let gpu_vram_mib = mib(8).zip(mib(9)).filter(|&(usada, total)| total > 0 && usada <= total);
    const KB_GB: f64 = 1024.0 * 1024.0;
    const B_GB: f64 = 1024.0 * 1024.0 * 1024.0;
    Some(Muestra {
        cpu: v[0] as f32,
        ram_total_gb: (v[1] / KB_GB) as f32,
        ram_libre_gb: (v[2] / KB_GB) as f32,
        disco_usado_gb: (v[3] / B_GB) as f32,
        disco_libre_gb: (v[4] / B_GB) as f32,
        gpu_temp: opc(6),
        gpu_uso: opc(7),
        gpu_vram_mib,
    })
}

/// Arranca el monitor. El proceso hijo se cierra al soltar el `Child` devuelto.
pub fn iniciar(tx: Sender<Muestra>, avisar: impl Fn() + Send + 'static) -> Option<Child> {
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT]).stdout(Stdio::piped()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let mut hijo = cmd.spawn().ok()?;
    let salida = hijo.stdout.take()?;
    std::thread::spawn(move || {
        for l in BufReader::new(salida).lines().map_while(Result::ok) {
            if let Some(m) = parsear(&l) {
                if tx.send(m).is_err() {
                    break;
                }
                avisar();
            }
        }
    });
    Some(hijo)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsea_con_gpu() {
        let m = parsear("M=26|33387520|4299161|152471126016|97066086400||53.91|51").unwrap();
        assert_eq!(m.cpu, 26.0);
        assert!((m.ram_total_gb - 31.84).abs() < 0.01);
        assert!((m.ram_pct() - 87.1).abs() < 0.2);
        assert!((m.disco_libre_gb - 90.4).abs() < 0.1);
        assert_eq!(m.gpu_temp, Some(53.91));
        assert_eq!(m.gpu_uso, Some(51.0));
    }

    #[test]
    fn parsea_vram_dedicada_y_ausente() {
        let vram = |fila| parsear(fila).unwrap().gpu_vram_mib;
        assert_eq!(vram("M=25|100|60|900|90||59.22|29|3502|12288"), Some((3502, 12288)));
        assert_eq!(vram("M=25|100|60|900|90||53|51|[N/A]|12288"), None);
        assert_eq!(vram("M=25|100|60|900|90||53|51|13000|12288"), None);
        assert_eq!(vram("M=25|100|60|900|90||53|51|0|0"), None);
        assert_eq!(vram("M=25|100|60|900|90||53|51"), None);
    }

    #[test]
    fn parsea_sin_gpu() {
        let m = parsear("M=10|100|50|1|1||").unwrap();
        assert_eq!(m.gpu_temp, None);
        assert!(parsear("ruido").is_none());
    }
}
