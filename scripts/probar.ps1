# Batería barata de HyperTask con la configuración aislada puesta (docs/operacion/pruebas.md).
# Uso: scripts\probar.ps1 [-SoloTests] [-SoloClippy]
param([switch]$SoloTests, [switch]$SoloClippy)

$ErrorActionPreference = 'Stop'
$repo = Split-Path $PSScriptRoot -Parent
Set-Location $repo

# Config aislada: jamás el estado real del usuario.
$lab = Join-Path 'D:\HyperTask-tmp' ('prueba-' + (Get-Date -Format 'yyyyMMdd-HHmmss'))
New-Item -ItemType Directory -Force -Path (Join-Path $lab 'rf'), (Join-Path $lab 'ht') | Out-Null
$env:RUSTYFILES_CONFIG_DIR = Join-Path $lab 'rf'
$env:HYPERTASK_CONFIG_DIR = Join-Path $lab 'ht'

$fail = 0
if (-not $SoloTests) {
    Write-Output '== cargo clippy --all-targets --locked -- -D warnings =='
    cargo clippy --all-targets --locked -- -D warnings
    if ($LASTEXITCODE -ne 0) { $fail = 1 }
}
if (-not $SoloClippy) {
    Write-Output '== cargo test --locked =='
    cargo test --locked
    if ($LASTEXITCODE -ne 0) { $fail = 1 }
}

Write-Output "Laboratorio usado: $lab"
if ($fail -ne 0) { Write-Output 'RESULTADO: FALLA'; exit 1 }
Write-Output 'RESULTADO: OK'
