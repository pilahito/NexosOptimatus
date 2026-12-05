$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
$inv = [Globalization.CultureInfo]::InvariantCulture
function Row([object[]]$cols) {
    $safe = foreach ($val in $cols) {
        if ($null -eq $val) { '' }
        else { [Convert]::ToString($val, $inv) -replace '[\t\r\n]', ' ' }
    }
    [Console]::WriteLine(($safe -join "`t"))
}
function Warn([string]$section) { Row @('W', $section) }

$os = $null
try {
    $os = Get-CimInstance Win32_OperatingSystem -OperationTimeoutSec 5
    Row @('M', $os.TotalVisibleMemorySize, $os.FreePhysicalMemory)
} catch { Warn 'Memoria total no disponible.' }

$adapter0 = @{}
$errors0 = @{}
$timer = [Diagnostics.Stopwatch]::StartNew()
try {
    foreach ($s in Get-NetAdapterStatistics -ErrorAction Stop) {
        $adapter0[$s.Name] = @($s.ReceivedBytes, $s.SentBytes)
        $errors0[$s.Name] = @($s.ReceivedPacketErrors, $s.OutboundPacketErrors)
    }
} catch { Warn 'Los contadores de red no están disponibles.' }

$cores = [int]$env:NUMBER_OF_PROCESSORS
if ($cores -lt 1) { $cores = 1 }
$samples = 0
foreach ($idx in 1..3) {
    try {
        $cpu = Get-CimInstance Win32_PerfFormattedData_PerfOS_Processor -Filter "Name='_Total'" -OperationTimeoutSec 5
        if ($null -ne $cpu.PercentProcessorTime) { Row @('C', $cpu.PercentProcessorTime) }
    } catch { if ($idx -eq 1) { Warn 'CPU total no disponible.' } }
    try {
        $procs = @(Get-CimInstance Win32_PerfFormattedData_PerfProc_Process -OperationTimeoutSec 5)
        if ($procs.Count -gt 0) {
            $samples++
            foreach ($proc in $procs) {
                if ($proc.IDProcess -le 0 -or $proc.Name -in @('Idle', '_Total')) { continue }
                Row @('P', ($proc.Name -replace '#\d+$', ''), ([double]$proc.PercentProcessorTime / $cores), $proc.WorkingSetPrivate)
            }
        }
    } catch { if ($idx -eq 1) { Warn 'Consumo por proceso no disponible.' } }
    try {
        $disk = Get-CimInstance Win32_PerfFormattedData_PerfDisk_PhysicalDisk -Filter "Name='_Total'" -OperationTimeoutSec 5
        if ($null -ne $disk.DiskReadBytesPersec) { Row @('D', $disk.DiskReadBytesPersec, $disk.DiskWriteBytesPersec) }
    } catch { if ($idx -eq 1) { Warn 'Actividad del disco no disponible.' } }
    if ($idx -lt 3) { Start-Sleep -Milliseconds 850 }
}
Row @('S', $samples)

try {
    $elapsed = [Math]::Max(0.01, $timer.Elapsed.TotalSeconds)
    foreach ($s in Get-NetAdapterStatistics -ErrorAction Stop) {
        if (-not $adapter0.ContainsKey($s.Name)) { continue }
        $old = $adapter0[$s.Name]
        $oldErrors = $errors0[$s.Name]
        if ($s.ReceivedBytes -lt $old[0] -or $s.SentBytes -lt $old[1]) { continue }
        Row @('N', $s.Name, (([double]$s.ReceivedBytes - $old[0]) * 8 / $elapsed / 1e6), (([double]$s.SentBytes - $old[1]) * 8 / $elapsed / 1e6), [Math]::Max(0, ([double]$s.ReceivedPacketErrors - $oldErrors[0])), [Math]::Max(0, ([double]$s.OutboundPacketErrors - $oldErrors[1])))
    }
} catch { Warn 'No se pudo completar la medición de red.' }

try {
    # Find-NetRoute consults Windows' routing table, without contacting the destination.
    $routes = @(Find-NetRoute -RemoteIPAddress '1.1.1.1' -ErrorAction Stop)
    $route = $routes | Where-Object { $_.PSObject.Properties['NextHop'] } | Select-Object -First 1
    if (!$route) { throw 'No IPv4 route' }
    $net = [Net.NetworkInformation.NetworkInterface]::GetAllNetworkInterfaces() | Where-Object {
        try { $_.GetIPProperties().GetIPv4Properties().Index -eq $route.InterfaceIndex } catch { $false }
    } | Select-Object -First 1
    $kind = switch ([int]$net.NetworkInterfaceType) { 6 {'Ethernet'} 71 {'Wi-Fi'} default {'Otra'} }
    $speed = if ($net.Speed -gt 0) { ([Math]::Round($net.Speed / 1e6, 1)).ToString($inv) + ' Mbps' } else { '' }
    Row @('R', $kind, $route.InterfaceAlias, $route.NextHop, $speed)
    if ($route.NextHop -and $route.NextHop -ne '0.0.0.0') {
        $ping = [Net.NetworkInformation.Ping]::new()
        try {
            foreach ($i in 1..5) {
                try {
                    $reply = $ping.Send([string]$route.NextHop, 600)
                    if ($reply.Status -eq 'Success') { Row @('G', $reply.RoundtripTime) }
                    else { Row @('G', '-') }
                } catch { Row @('G', '-') }
                Start-Sleep -Milliseconds 100
            }
        } finally { $ping.Dispose() }
    }
} catch { Warn 'Windows no encontró una ruta IPv4 que se pueda identificar.' }
