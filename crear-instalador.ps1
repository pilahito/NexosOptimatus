# Crea el instalador de NexosOptimatus: dist\NexosOptimatus-Setup-<versión>.exe
# El instalador lleva el programa dentro, así que primero se compila la app.
param([switch]$SinCompilarApp)
$ErrorActionPreference = 'Stop'
$raiz = $PSScriptRoot
Set-Location $raiz

if (-not $SinCompilarApp) {
    Write-Host '1/2  Compilando NexosOptimatus...' -ForegroundColor Cyan
    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw 'No se pudo compilar la app.' }
}
if (-not (Test-Path "$raiz\target\release\nexos-optimatus.exe")) { throw 'Falta target\release\nexos-optimatus.exe' }

Write-Host '2/2  Compilando el instalador...' -ForegroundColor Cyan
# Misma carpeta target que la app: reutiliza egui ya compilado.
cargo build --release --manifest-path "$raiz\instalador\Cargo.toml" --target-dir "$raiz\target"
if ($LASTEXITCODE -ne 0) { throw 'No se pudo compilar el instalador.' }

$version = (Select-String -Path "$raiz\instalador\Cargo.toml" -Pattern '^version\s*=\s*"(.+)"').Matches[0].Groups[1].Value
New-Item -ItemType Directory -Force "$raiz\dist" | Out-Null
$salida = "$raiz\dist\NexosOptimatus-Setup-$version.exe"
Copy-Item "$raiz\target\release\nexos-instalador.exe" $salida -Force
$hash = (Get-FileHash $salida -Algorithm SHA256).Hash
$mb = [math]::Round((Get-Item $salida).Length / 1MB, 1)
Write-Host "Listo: $salida ($mb MB)" -ForegroundColor Green
Write-Host "SHA-256: $hash"
