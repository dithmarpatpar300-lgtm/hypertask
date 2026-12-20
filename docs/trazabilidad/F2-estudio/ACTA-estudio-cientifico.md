# Acta · Estudio científico de HyperTask (F2)

**Objeto:** entender en detalle y profundidad cómo funciona HyperTask (fork en v0.3.0) **antes** del primer cambio de código. Rama de trabajo: `experimental` (desde `dev` @ `b000546`). El producto del estudio es `Architecture.md` (raíz del repo), vivo y actualizable.

**Método:** investigación por paquetes sobre el código fuente (clase R1/A según paquete). Toda afirmación técnica lleva evidencia `archivo:línea`. Lo que no se pudo verificar se marca **no verificado** — no se completa con supuestos.

## Paquetes de estudio

| # | Paquete | Alcance | Parcial |
| --- | --- | --- | --- |
| P1 | Arranque y ventana | `src/main.rs`, `args.rs`, `app.rs`, `rail.rs`, `statusbar.rs`, `win/single.rs`, `win/elevate.rs`, ciclo de vida, instancia única, elevación | `parciales/P1-arranque-ventana.md` |
| P2 | Colector y snapshot | `src/collector.rs`, `snapshot.rs`, `blocking.rs`, `history.rs`, `win/sysproc.rs`, `win/process.rs` | `parciales/P2-colector-snapshot.md` |
| P3 | Processes e inspector | `src/procs/**`, `src/inspector/**`, `src/connections.rs`, `src/leaks.rs`, `src/rules.rs` (uso en procesos) | `parciales/P3-procs-inspector.md` |
| P4 | Performance y gráficos | `src/perf.rs`, `src/chart/**`, `src/motion/**`, `src/sensors.rs`, `src/win/pdh.rs`, `win/hwinfo.rs`, `win/sensors.rs`, `win/netetw.rs` | `parciales/P4-perf-graficos.md` |
| P5 | Services, acciones y teclado | `src/services.rs`, `registry.rs`, `palette/**`, `keys.rs`, `win/services.rs`, `win/shell.rs`, `shortcut.rs`, `startup.rs`, `win/startup.rs`, `win/shortcut.rs` | `parciales/P5-services-acciones.md` |
| P6 | Tema, estado, iconos e i18n | `src/look/**`, `glass.rs`, `state.rs`, `rules.rs`, `icons.rs`, `win/icons.rs`, `text.rs`, `i18n.rs`, `i18n_en.rs`, `empty.rs`, `skeleton.rs`, `format.rs`, `win/{appinfo,filelock,registry,replace,mod}.rs` | `parciales/P6-tema-estado-i18n.md` |

## Registro de hallazgos (se actualiza a medida que se descubre)

### Línea base

- **H-00 (contexto):** el build local **no** está verificado: ningún `cargo build/test` completó en esta PC (fetch de dependencias cortado por timeout el 2026-12-20). Todo lo de este estudio sale de **lectura del código**, no de ejecución. → `ESTADO-para-retomar.md`.

### Hallazgos

_(Se van agregando a medida que cada parcial confirma: id, afirmación, evidencia `archivo:línea`, y a qué sección de `Architecture.md` alimenta.)_

| ID | Hallazgo | Evidencia | Va a Architecture.md § |
| --- | --- | --- | --- |
| H-01 | Canal colector→UI de 1 slot: si la ventana se atrasa, el snapshot se descarta y la UI salta al fresco | `src/collector.rs:115,138-141` | §4 |
| H-02 | Primera pasada tras Sleep = `Prime`: recolecta y no publica, para no promediar el sueño | `src/collector.rs:71-75,98-100` | §4 |
| H-03 | Tier Hidden (5 s) inalcanzable: `background_need` nunca pasa a `true` en producción | `src/collector.rs:171-173,197` | §4 |
| H-04 | Pausa Ctrl congela páginas, no el colector; el historial sigue alimentándose | `src/keys.rs:122-124`, `src/app.rs:371-375` | §4 |
| H-05 | Identidad por `ProcKey` (PID+FILETIME); GPU/red/ventanas solo por PID (ventana de ~1 s ante reutilización) | `src/collector.rs:157-158`, `src/win/pdh.rs:320-332`, `src/win/netetw.rs:85-87` | §4 |
| H-06 | `blocking::run`: un hilo por llamada, sin pool/timeout/cancelación; si el hilo no nace → `None` | `src/blocking.rs:9-22` | §4 |
| H-07 | Precedencia de tema cerrada; `--theme` solo si no existe `settings.toml`; archivo roto conserva el look anterior | `src/look/resolve.rs:61-95`, `src/main.rs:57`, `src/look/watch.rs:59-113` | §8 |
| H-08 | El estado es `state.json` (no `state.toml`); parseo por campo, escritura debounce 600 ms atómica | `src/state.rs:44-84`, `src/app.rs:869-888` | §8 |
| H-09 | Reglas por app: clave = exe en minúsculas; `rules.toml` roto ⇒ `Broken` y nada lo pisa; borrar regla no deshace lo aplicado | `src/rules.rs:97-99,264-270` | §8 |
| H-10 | `empty::layout` pura; asimetría: Processes/Now pasan `error: None` fijo y `Failed` es inalcanzable ahí | `src/empty.rs:61-78`, `src/procs/view.rs:1063` | §8 |
| H-11 | HyperGlass nunca arranca en Win10; el comentario «Mica desde 22000» (`resolve.rs:16`) contradice la guarda real | `src/look/watch.rs:53-57` | §8 |
| H-12 | Arranque en orden estricto: helper elevado → `--after` (5 s) → instancia única por SID → ventana; fallo de pipe degrada a ventana propia | `src/main.rs:50-68`, `src/win/single.rs:50-69,74-81` | §3 |
| H-13 | Tres caminos de elevación distintos (ShellExecuteW / helper SEE_MASK_NOCLOSEPROCESS / rechazo) | `src/win/shell.rs:228-246`, `src/win/elevate.rs:26-60` | §3 |
| H-14 | Eficiencia en Win32 = 2 llamadas no atómicas (throttling + Idle): fallo parcial deja medio cambio; prioridad/efficiency no protegen a HyperTask mismo | parcial P3 (`win/process.rs:122,207`) | §5 |
| H-15 | Inspector: máx. 3 lecturas en vuelo, paciencia 5 s, 8 atascadas bloquean, caché 64 FIFO; Copy details espera si `Loading` | `src/inspector/details.rs` | §5 |
| H-16 | CPU/RAM no vienen de PDH (`GetSystemTimes` / `GlobalMemoryStatusEx`); doc PDH y código discrepan en la primera muestra (no verificado en vivo) | `src/win/pdh.rs:4-5,191-217` | §6 |
| H-17 | `sparkline` reconstruye el `Path` cada frame (no triángulos cacheados como dice el README); `motion` lo usa la animación de filas, no el flujo de gráficos | `src/chart/sparkline.rs:55-85`, `src/motion/mod.rs:8-10` | §6 |
| H-18 | Servicios: 3 s solo visible, fase 2 (grupo/arranque) en hilo aparte con caché; timeout de lectura 8 s no abandona | `src/services.rs:35,295-305`, `src/win/services.rs:241-269` | §7 |
| H-19 | `registry.rs` es la única fuente de títulos/atajos de ventana; las acciones de página viven a mano en la paleta (dos sitios) | `src/registry.rs`, `src/app.rs:761-765` | §7 |
| H-20 | Startup ya existe de punta a punta sobre `rf-startup` (escribe `StartupApproved`, no borra); tienden a faltar RunOnce/políticas y textos fuera de i18n | `src/win/startup.rs:361-413` | §7 |

## Decisiones del estudio

- **D-F2-1 (2026-12-20):** ningún cambio de código hasta cerrar el estudio y que Dithmar lo valide. `experimental` es primero rama de estudio; los cambios de código irán después, por órdenes.
- **D-F2-2:** `Architecture.md` vive en la raíz y se actualiza con cada hallazgo confirmado; el Acta conserva el *porqué* y la evidencia de cada afirmación.

## Estado del estudio

- [x] P1 · [x] P2 · [x] P3 · [x] P4 · [x] P5 · [x] P6
- [x] Síntesis en `Architecture.md` · [ ] Validación de Dithmar

**Avance:** los 6 paquetes cerrados (parciales en `parciales/P1…P6`), síntesis completa en `Architecture.md` §3–§13 (hallazgos H-01…H-20). Estudio estático: nada se ejecutó; lo no verificado quedó en §13.11. **Siguiente paso: validación de Dithmar**; recién después, primer cambio de código por orden.
