# Versión, release y kit · HyperTask

Adaptado de Registro HIS (`version-y-kit.md`) a este proyecto: el «kit» es el zip de release de upstream por arquitectura.

## 1. Ramas

- `main`: estable publicada. Solo se mueve por avance rápido (`git merge --ff-only dev`) cuando Dithmar lo pide, con etiqueta anotada `vX.Y.Z` sobre el commit de la versión. Nunca `--force`.
- `dev`: integración; commit solo el orquestador.
- La línea base actual es **v0.3.0** (`132f299`), declarada por Dithmar el 2026-12-20: `main` y `dev` parten de ahí (el fork ya traía esa etiqueta; ver `ESTADO-para-retomar.md`).

## 2. Compilar desde un árbol limpio

1. Worktree limpio del commit de la versión (sin cambios sin guardar), en `D:\HyperTask-tmp\release-<x.y.z>\`.
2. `scripts\probar.ps1` en verde (clippy `-D warnings` + tests) sobre ese árbol.
3. `cargo build --release` para x64; para ARM64, el target `aarch64-pc-windows-msvc` si está instalado (si no, se declara «no verificado en ARM64», no se finge).
4. Huella: `Get-FileHash -Algorithm SHA256` del `.exe` y del `.zip`.

## 3. El paquete (kit)

- `hypertask-<x.y.z>-x64.zip` y `-arm64.zip`, cada uno con su `.sha256` al lado, contenido en la raíz (el `.exe` suelto adentro), como hace upstream.
- Control antes de entregar: ningún secreto ni `.env*` (salvo `.env.example`, que no lleva claves), ninguna captura sin difuminar, y las huellas escritas coinciden con `Get-FileHash`.
- Copia de trabajo en el laboratorio; la entrega es el zip (y carpeta) que Dithmar pida en su Escritorio o el respaldo en el release de GitHub si él lo aprueba.

## 4. El ensayo (clase V, `ensayador` independiente)

Lo hace quien no armó el paquete y no lo corrige. Veredicto: «listo para instalar» o «no listo». Siempre:

1. Descomprimir, correr con config aislada del laboratorio: la ventana abre, lee el sistema y dibuja sin colgarse (captura difuminada).
2. Repetir el arranque: no cambia nada ni pisa la config real del usuario.
3. Comprobar que el binario es el de la versión (huella) y que la arq. declarada es la real.
4. Lo no ensayado se dice siempre (p. ej. ARM64 real, Win10, con administrador, rustyfiles real).

Hallazgos con gravedad × costo; si es medio o más, se corrige y se re-ensaya solo lo que cambió. La batería completa corre esta única vez.

## 5. No se ensaya aquí

Administrador real (HKLM/ETW/servicios), máquinas ajenas y el Dock de rustyfiles real: los prueba Dithmar. Lo que él no probó se declara no verificado.
