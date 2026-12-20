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
| — | (pendiente de parciales P1–P6) | | |

## Decisiones del estudio

- **D-F2-1 (2026-12-20):** ningún cambio de código hasta cerrar el estudio y que Dithmar lo valide. `experimental` es primero rama de estudio; los cambios de código irán después, por órdenes.
- **D-F2-2:** `Architecture.md` vive en la raíz y se actualiza con cada hallazgo confirmado; el Acta conserva el *porqué* y la evidencia de cada afirmación.

## Estado del estudio

- [ ] P1 · [ ] P2 · [ ] P3 · [ ] P4 · [ ] P5 · [ ] P6
- [ ] Síntesis en `Architecture.md` · [ ] Validación de Dithmar
