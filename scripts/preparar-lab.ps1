# Crea la carpeta de laboratorio de una sesión y su acta.
# Uso: scripts\preparar-lab.ps1 -Rol codificador -Tema colector-flake [-Fase F1-inicio]
param(
    [Parameter(Mandatory = $true)][string]$Rol,
    [Parameter(Mandatory = $true)][string]$Tema,
    [string]$Fase = 'F1-inicio'
)

$ErrorActionPreference = 'Stop'
$root = 'D:\HyperTask-tmp'
$stamp = Get-Date -Format 'yyyyMMdd'
$name = "$stamp-$Rol-$Tema"
$dir = Join-Path $root $name
if (Test-Path $dir) { throw "Ya existe: $dir" }

New-Item -ItemType Directory -Force -Path $dir, (Join-Path $dir 'rf'), (Join-Path $dir 'ht') | Out-Null

$repo = Split-Path $PSScriptRoot -Parent
$actaDir = Join-Path $repo "docs\trazabilidad\$Fase\temporales"
New-Item -ItemType Directory -Force -Path $actaDir | Out-Null
$acta = Join-Path $actaDir "$name.md"
$now = Get-Date -Format 'yyyy-MM-dd HH:mm'
@"
# Acta de temporales · $name

- Carpeta: `$dir`
- Sesión: $Rol · Tema: $Tema · Fase: $Fase
- Creada: $now

## Contenido

_(anotar qué se guarda aquí; nada sensible ni estado real)_

## Cierre

- [ ] Acta cerrada antes de borrar (fecha: ___)
- [ ] Borrado confirmado: la carpeta ya no existe y no quedan procesos de esta sesión.
"@ | Set-Content -Path $acta -Encoding UTF8

Write-Output "LAB=$dir"
Write-Output "ACTA=$acta"
Write-Output 'Para probar en ventana, en ESA sesión de PowerShell (nunca la config real del usuario):'
Write-Output "`$env:RUSTYFILES_CONFIG_DIR = '$dir\rf'"
Write-Output "`$env:HYPERTASK_CONFIG_DIR  = '$dir\ht'"
