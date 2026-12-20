# Pruebas · HyperTask

La batería heredada de upstream (CI la corre igual): `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, y builds release x64 + ARM64. `scripts\probar.ps1` la corre con la configuración aislada (ver abajo).

## 1. Quién corre qué

- **Pruebas caras, una sola vez**, quien entrega el código, al final, con el árbol terminado y solo si el encargo lo pide.
- **Fallo chico = prueba exclusiva de esa parte:** una prueba nueva de esa pieza (con contraprueba: sin el arreglo, falla) + lo barato. No se rehace todo el proyecto.
- Quien revisa lee el resultado y **no repite** las pruebas, salvo que dude de una cifra.
- La batería completa corre **una sola vez, al cierre de la versión** (la corre el `ensayador`, clase V).

## 2. Comandos

```powershell
scripts\probar.ps1                    # clippy + tests, con config aislada del laboratorio
scripts\probar.ps1 -SoloTests         # solo cargo test --locked
scripts\probar.ps1 -SoloClippy        # solo clippy -D warnings
scripts\probar.ps1 -Offline           # sin red: falla rápido si falta una dependencia en caché
cargo build --release                 # el binario: target\release\hypertask.exe
cargo run -- --lang en                # probar en ventana (con config aislada puesta: §3)
```

**Toolchain (2026-12-20):** la dependencia `rf-gpui` usa features inestables y **exige nightly** (`rustup toolchain install nightly --profile minimal` + `rustup component add --toolchain nightly clippy`); con stable (1.97/1.99) no compila ni el código sin tocar. Usar siempre `$env:RUSTUP_TOOLCHAIN='nightly-x86_64-pc-windows-msvc'` al correr el script.

**Anti-cuelgue (obligatorio usar el script, no cargo a pelo):** cada llamada a cargo corre con tope (`-TimeoutSec`, 600 por omisión; el `fetch` inicial con 180 s) y al pasarlo se mata el árbol de procesos completo. Un fetch de red colgado dejó la batería 40+ minutos sin avanzar el 2026-12-20; con el tope, se corta solo, dice `TIMEOUT` y sale con fallo. Por eso el script pone además `CARGO_HTTP_TIMEOUT`, límite de velocidad baja y un solo reintento de red.

## 3. Probar en ventana, siempre aislado

```powershell
$env:RUSTYFILES_CONFIG_DIR = 'D:\HyperTask-tmp\<carpeta>\rf'   # vacía
$env:HYPERTASK_CONFIG_DIR  = 'D:\HyperTask-tmp\<carpeta>\ht'   # vacía
cargo run -- --lang en
```

- Nunca con la configuración real del usuario (ni leer su tema ni escribir su estado).
- Solo una HyperTask a la vez: si la del usuario está abierta, el segundo arranque trae la ventana existente al frente y no prueba nada — cerrarla primero, con el sí de Dithmar.
- Sin administrador como parte de una prueba; sin terminar procesos reales. Para «Terminar tarea» se prueba contra procesos propios sembrados para la prueba.
- Capturas: difuminar nombres/rutas sensibles antes de guardarlas; van al laboratorio, no al repo, salvo la del informe de la versión (difuminada).

## 4. Si un test falla

Correrlo primero en `main` limpio (mismo comando). Si falla ahí también, es preexistente: se dice en la entrega y se deja en paz. Si solo falla en la rama, es problema del cambio.

## 5. Lo que se declara

Cada informe separa **verificado** (comando + salida) de **no verificado** (y por qué). «Compila y los tests pasan» no es «funciona en ventana»: si nunca corrió en una ventana real, se dice.
