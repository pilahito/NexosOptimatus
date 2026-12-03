//! Información de hardware por pestañas (solo lectura).
//! El script devuelve líneas "Sección|Grupo|Clave|Valor" para no depender de JSON.

use crate::sistema::powershell;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Grupo {
    pub titulo: String,
    pub filas: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seccion {
    pub nombre: String,
    pub grupos: Vec<Grupo>,
}

pub const ORDEN: [&str; 7] = ["Procesador", "Gráfica", "Memoria", "Placa base", "Almacenamiento", "Red", "Windows"];

const SCRIPT: &str = r#"
$ErrorActionPreference='SilentlyContinue'
function L($s,$g,$k,$v){ if($null -ne $v -and "$v" -ne ''){ "$s|$g|$k|$v" } }
$c=Get-CimInstance Win32_Processor | Select-Object -First 1
L 'Procesador' $c.Name 'Núcleos' $c.NumberOfCores
L 'Procesador' $c.Name 'Hilos' $c.NumberOfLogicalProcessors
L 'Procesador' $c.Name 'Frecuencia base' ("{0:N2} GHz" -f ($c.MaxClockSpeed/1000))
L 'Procesador' $c.Name 'Caché L2' ("{0} MB" -f [math]::Round($c.L2CacheSize/1024,1))
L 'Procesador' $c.Name 'Caché L3' ("{0} MB" -f [math]::Round($c.L3CacheSize/1024,1))
L 'Procesador' $c.Name 'Zócalo' $c.SocketDesignation
L 'Procesador' $c.Name 'Virtualización' $(if($c.VirtualizationFirmwareEnabled){'Activada'}else{'Desactivada o no disponible'})
foreach($g in Get-CimInstance Win32_VideoController){
  L 'Gráfica' $g.Name 'Controlador' $g.DriverVersion
  L 'Gráfica' $g.Name 'Resolución' $g.VideoModeDescription
  L 'Gráfica' $g.Name 'Frecuencia' $(if($g.CurrentRefreshRate){"$($g.CurrentRefreshRate) Hz"})
}
if(Get-Command nvidia-smi -ErrorAction SilentlyContinue){
  $n=(nvidia-smi --query-gpu=name,driver_version,memory.total,pcie.link.gen.max,pcie.link.width.max,power.limit --format=csv,noheader,nounits) -split ', '
  L 'Gráfica' $n[0] 'Controlador NVIDIA' $n[1]
  L 'Gráfica' $n[0] 'Memoria de vídeo' "$($n[2]) MB"
  L 'Gráfica' $n[0] 'PCIe' "Gen $($n[3]) x$($n[4])"
  L 'Gráfica' $n[0] 'Límite de energía' "$($n[5]) W"
}
$arr=Get-CimInstance Win32_PhysicalMemoryArray | Select-Object -First 1
$mods=@(Get-CimInstance Win32_PhysicalMemory)
L 'Memoria' 'Resumen' 'Total' ("{0} GB" -f [math]::Round((($mods | Measure-Object Capacity -Sum).Sum)/1GB))
L 'Memoria' 'Resumen' 'Ranuras' ("{0} usadas de {1}" -f $mods.Count, $arr.MemoryDevices)
L 'Memoria' 'Resumen' 'Canales' $(if($mods.Count -ge 2){'Doble canal (probable)'}else{'Un canal'})
foreach($m in $mods){
  $t=$m.DeviceLocator
  L 'Memoria' $t 'Capacidad' ("{0} GB" -f [math]::Round($m.Capacity/1GB))
  L 'Memoria' $t 'Velocidad configurada' "$($m.ConfiguredClockSpeed) MT/s"
  L 'Memoria' $t 'Velocidad del módulo' "$($m.Speed) MT/s"
  L 'Memoria' $t 'Fabricante' $m.Manufacturer
  L 'Memoria' $t 'Modelo' ($m.PartNumber).Trim()
}
$b=Get-CimInstance Win32_BaseBoard; $bi=Get-CimInstance Win32_BIOS
L 'Placa base' 'Placa' 'Fabricante' $b.Manufacturer
L 'Placa base' 'Placa' 'Modelo' $b.Product
L 'Placa base' 'BIOS' 'Versión' $bi.SMBIOSBIOSVersion
L 'Placa base' 'BIOS' 'Fecha' $(if($bi.ReleaseDate){$bi.ReleaseDate.ToString('dd/MM/yyyy')})
L 'Placa base' 'BIOS' 'Fabricante' $bi.Manufacturer
foreach($d in Get-PhysicalDisk){
  $t=$d.FriendlyName
  L 'Almacenamiento' $t 'Tipo' "$($d.MediaType) · $($d.BusType)"
  L 'Almacenamiento' $t 'Capacidad' ("{0:N0} GB" -f ($d.Size/1GB))
  L 'Almacenamiento' $t 'Salud' $d.HealthStatus
}
foreach($v in Get-Volume | Where-Object DriveLetter | Sort-Object DriveLetter){
  L 'Almacenamiento' ("Unidad $($v.DriveLetter):") 'Libre' ("{0:N1} GB de {1:N1} GB" -f ($v.SizeRemaining/1GB), ($v.Size/1GB))
  L 'Almacenamiento' ("Unidad $($v.DriveLetter):") 'Sistema de archivos' $v.FileSystem
  L 'Almacenamiento' ("Unidad $($v.DriveLetter):") 'Etiqueta' $v.FileSystemLabel
}
foreach($a in Get-NetAdapter -Physical){
  $t=$a.InterfaceDescription
  L 'Red' $t 'Nombre' $a.Name
  L 'Red' $t 'Estado' $a.Status
  L 'Red' $t 'Velocidad' $a.LinkSpeed
}
$cv=Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'; $os=Get-CimInstance Win32_OperatingSystem
L 'Windows' 'Sistema' 'Edición' $cv.EditionID
L 'Windows' 'Sistema' 'Versión' $cv.DisplayVersion
L 'Windows' 'Sistema' 'Compilación' "$($cv.CurrentBuild).$($cv.UBR)"
L 'Windows' 'Sistema' 'Arquitectura' $os.OSArchitecture
L 'Windows' 'Sistema' 'Instalado' $os.InstallDate.ToString('dd/MM/yyyy')
L 'Windows' 'Sistema' 'Último arranque' $os.LastBootUpTime.ToString('dd/MM/yyyy HH:mm')
L 'Windows' 'Equipo' 'Nombre' $env:COMPUTERNAME
L 'Windows' 'Equipo' 'Usuario' $env:USERNAME
"#;

pub fn recoger() -> Vec<Seccion> {
    interpretar(&powershell(SCRIPT).texto)
}

pub fn interpretar(texto: &str) -> Vec<Seccion> {
    let mut secciones: Vec<Seccion> =
        ORDEN.iter().map(|n| Seccion { nombre: (*n).into(), grupos: Vec::new() }).collect();
    for l in texto.lines() {
        let p: Vec<&str> = l.splitn(4, '|').collect();
        if p.len() != 4 {
            continue;
        }
        let Some(sec) = secciones.iter_mut().find(|s| s.nombre == p[0]) else { continue };
        let titulo = p[1].trim();
        let g = match sec.grupos.iter().position(|g| g.titulo == titulo) {
            Some(i) => &mut sec.grupos[i],
            None => {
                sec.grupos.push(Grupo { titulo: titulo.into(), filas: Vec::new() });
                sec.grupos.last_mut().expect("recién insertado")
            }
        };
        g.filas.push((p[2].trim().into(), p[3].trim().into()));
    }
    secciones
}

/// Una ranura de memoria: nombre de la ranura y, si está ocupada, su descripción corta.
#[derive(Clone, Debug, PartialEq)]
pub struct Ranura {
    pub nombre: String,
    pub modulo: Option<String>,
}

/// Saca las ranuras DIMM de la sección Memoria: las ocupadas con su módulo y las vacías hasta el total.
pub fn ranuras(memoria: &Seccion) -> Vec<Ranura> {
    let mut lista: Vec<Ranura> = memoria
        .grupos
        .iter()
        .filter(|g| g.titulo != "Resumen")
        .map(|g| {
            let dato = |k: &str| g.filas.iter().find(|(c, _)| c == k).map(|(_, v)| v.as_str());
            let partes: Vec<&str> = [dato("Capacidad"), dato("Velocidad configurada"), dato("Fabricante")].into_iter().flatten().collect();
            Ranura { nombre: g.titulo.clone(), modulo: Some(partes.join(" · ")) }
        })
        .collect();
    // "N usadas de M": M es el total de ranuras de la placa.
    let total = memoria
        .grupos
        .iter()
        .find(|g| g.titulo == "Resumen")
        .and_then(|g| g.filas.iter().find(|(k, _)| k == "Ranuras"))
        .and_then(|(_, v)| v.rsplit(' ').next())
        .and_then(|n| n.parse::<usize>().ok())
        .unwrap_or(lista.len());
    let ocupadas = lista.len();
    for i in ocupadas..total.max(ocupadas) {
        lista.push(Ranura { nombre: format!("Ranura {}", i + 1), modulo: None });
    }
    lista
}

/// Informe en texto plano para copiar y pegar (foros, Discord, soporte).
pub fn texto(secciones: &[Seccion]) -> String {
    let mut s = format!("Informe de hardware — {}\n", crate::NOMBRE);
    for sec in secciones.iter().filter(|s| !s.grupos.is_empty()) {
        s += &format!("\n== {} ==\n", sec.nombre);
        for g in &sec.grupos {
            s += &format!("[{}]\n", g.titulo);
            for (k, v) in &g.filas {
                s += &format!("  {k}: {v}\n");
            }
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agrupa_por_seccion_y_grupo() {
        let t = "ruido\nMemoria|DIMM A1|Capacidad|16 GB\nMemoria|DIMM B1|Capacidad|16 GB\n\
                 Memoria|DIMM A1|Fabricante|Kingston\nRed|Realtek|Estado|Up\nOtra|x|y|z\n";
        let s = interpretar(t);
        assert_eq!(s.len(), ORDEN.len());
        let mem = s.iter().find(|s| s.nombre == "Memoria").unwrap();
        assert_eq!(mem.grupos.len(), 2);
        assert_eq!(mem.grupos[0].filas, vec![("Capacidad".into(), "16 GB".into()), ("Fabricante".into(), "Kingston".into())]);
        assert_eq!(s.iter().find(|s| s.nombre == "Red").unwrap().grupos[0].titulo, "Realtek");
    }

    #[test]
    fn valor_con_barra() {
        let s = interpretar("Windows|Sistema|Compilación|26200.9711|extra");
        assert_eq!(s[6].grupos[0].filas[0].1, "26200.9711|extra");
    }

    #[test]
    fn ranuras_ocupadas_y_vacias() {
        let t = "Memoria|Resumen|Ranuras|2 usadas de 4\nMemoria|DIMM A2|Capacidad|16 GB\nMemoria|DIMM A2|Fabricante|Kingston\nMemoria|DIMM B2|Capacidad|16 GB\n";
        let s = interpretar(t);
        let r = ranuras(s.iter().find(|s| s.nombre == "Memoria").unwrap());
        assert_eq!(r.len(), 4);
        assert_eq!(r[0].modulo.as_deref(), Some("16 GB · Kingston"));
        assert_eq!(r.iter().filter(|x| x.modulo.is_none()).count(), 2);
    }

    #[test]
    fn informe_en_texto() {
        let s = interpretar("Red|Realtek|Estado|Up");
        let t = texto(&s);
        assert!(t.contains("== Red =="));
        assert!(t.contains("  Estado: Up"));
        assert!(!t.contains("== Memoria =="), "las secciones vacías no salen");
    }
}
