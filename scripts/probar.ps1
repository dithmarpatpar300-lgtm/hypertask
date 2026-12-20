# Batería barata de HyperTask con la configuración aislada puesta (docs/operacion/pruebas.md).
# Uso: scripts\probar.ps1 [-SoloTests] [-SoloClippy] [-Offline] [-TimeoutSec 600]
#
# Anti-cuelgue (2026-12-20): cada llamada a cargo corre con tope de tiempo y, si se
# pasa, se mata el árbol de procesos (cargo + rustc/git hijos). Sin esto, un fetch
# de red colgado dejó la batería 40+ minutos sin avanzar. Con -Offline no se toca
# la red: falla rápido y claro si falta una dependencia en caché.
param(
    [switch]$SoloTests,
    [switch]$SoloClippy,
    [switch]$Offline,
    [int]$TimeoutSec = 600
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path $PSScriptRoot -Parent
Set-Location $repo

# Rede con techo: un índice/repo lento no puede quedarse para siempre.
$env:CARGO_HTTP_TIMEOUT = '30'
$env:CARGO_HTTP_LOW_SPEED_LIMIT = '1024'
$env:CARGO_NET_RETRY = '1'
if ($Offline) { $env:CARGO_NET_OFFLINE = 'true' }

# Config aislada: jamás el estado real del usuario.
$lab = Join-Path 'D:\HyperTask-tmp' ('prueba-' + (Get-Date -Format 'yyyyMMdd-HHmmss'))
New-Item -ItemType Directory -Force -Path (Join-Path $lab 'rf'), (Join-Path $lab 'ht') | Out-Null
$env:RUSTYFILES_CONFIG_DIR = Join-Path $lab 'rf'
$env:HYPERTASK_CONFIG_DIR = Join-Path $lab 'ht'

function Invoke-Cargo {
    param([Parameter(Mandatory = $true)][string[]]$Arguments, [int]$Seconds)
    $tag = [guid]::NewGuid().ToString('N').Substring(0, 8)
    $out = Join-Path $lab "cargo-$tag.out.txt"
    $err = Join-Path $lab "cargo-$tag.err.txt"
    $argsLine = ($Arguments | ForEach-Object { '"' + $_ + '"' }) -join ' '
    # Por cmd con archivo de código de salida: en PowerShell 5.1, Start-Process no entrega
    # $p.ExitCode (queda vacío con el proceso ya salido; comprobado el 2026-12-20).
    $exitFile = Join-Path $lab "cargo-$tag.exit.txt"
    # Ojo: !ERRORLEVEL! con /v:on (con %ERRORLEVEL% se expandiría antes de correr cargo).
    $cmdLine = "cargo $argsLine > `"$out`" 2> `"$err`" & echo !ERRORLEVEL! > `"$exitFile`""
    $p = Start-Process -FilePath 'cmd.exe' -ArgumentList "/v:on /c $cmdLine" -PassThru -NoNewWindow
    try {
        Wait-Process -Id $p.Id -Timeout $Seconds -ErrorAction Stop
    } catch {
        # Se pasó el tope: matar el árbol entero (hijos incluidos) y salir con fallo claro.
        & taskkill.exe /PID $p.Id /T /F 2>$null | Out-Null
        Write-Host "TIMEOUT tras $Seconds s en: cargo $argsLine"
        Write-Host 'Salida hasta el corte (stderr):'
        if (Test-Path $err) { Get-Content $err -Tail 20 | ForEach-Object { Write-Host $_ } }
        return 124
    }
    # Write-Host y no la salida de la función: el único retorno capturado es el código.
    if (Test-Path $out) { Get-Content $out | ForEach-Object { Write-Host $_ } }
    if (Test-Path $err) { Get-Content $err | ForEach-Object { Write-Host $_ } }
    if (Test-Path $exitFile) { return [int](Get-Content $exitFile -Raw).Trim() }
    return 1
}

$extra = @()
if ($Offline) { $extra = @('--offline') }

$fail = 0

# 1) Dependencias primero, con tope corto: si la red cuelga, se corta aquí y no en clippy/test.
if (-not $Offline) {
    Write-Output '== cargo fetch --locked (tope 180 s) =='
    $fetchSecs = [Math]::Min($TimeoutSec, 180)
    $rc = @(Invoke-Cargo -Arguments (@('fetch', '--locked') + $extra) -Seconds $fetchSecs)[-1]
    if ($rc -ne 0) {
        Write-Output "RESULTADO: FALLA (fetch no terminó en $fetchSecs s o falló; revisa la red o corre con -Offline si las dependencias ya están en caché)"
        exit 1
    }
}

# 2) Clippy y tests, cada uno con su tope.
if (-not $SoloTests) {
    Write-Output "== cargo clippy --all-targets --locked -D warnings (tope $TimeoutSec s) =="
    $rc = @(Invoke-Cargo -Arguments (@('clippy', '--all-targets', '--locked') + $extra + @('--', '-D', 'warnings')) -Seconds $TimeoutSec)[-1]
    if ($rc -ne 0) { $fail = 1 }
}
if (-not $SoloClippy) {
    Write-Output "== cargo test --locked (tope $TimeoutSec s) =="
    $rc = @(Invoke-Cargo -Arguments (@('test', '--locked') + $extra) -Seconds $TimeoutSec)[-1]
    if ($rc -ne 0) { $fail = 1 }
}

Write-Output "Laboratorio usado: $lab"
if ($fail -ne 0) { Write-Output 'RESULTADO: FALLA'; exit 1 }
Write-Output 'RESULTADO: OK'
