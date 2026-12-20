# Architecture · HyperTask

Documento técnico vivo del fork `dithmarpatpar300-lgtm/hypertask` sobre la base **v0.3.0** de `gelenmedya/hypertask`. Se alimenta del estudio científico F2 (`docs/trazabilidad/F2-estudio/ACTA-estudio-cientifico.md`); sus parciales P1–P6 son la evidencia y este archivo es la síntesis. Toda afirmación lleva `archivo:línea`; lo no verificado se marca como tal.

> **Aviso de verificación:** al levantarse el fork el build local **no** estaba verificado (ningún `cargo build/test` terminó en esta PC; ver `docs/trazabilidad/ESTADO-para-retomar.md`). Todo lo aquí descrito sale de lectura del código v0.3.0, no de ejecución.

## 1. Mapa mental general

```mermaid
flowchart TB
    subgraph UI["Hilo de la ventana (GPUI) - SOLO dibuja"]
        APP["app.rs<br/>ventana, páginas, rail, barra de estado"]
        PROCS["procs/ + inspector/<br/>tabla de procesos"]
        PERF["perf.rs + chart/ + motion/<br/>rendimiento"]
        SVC["services.rs<br/>servicios"]
        LOOK["look/ + glass.rs<br/>tema rustyfiles + HyperGlass"]
    end
    subgraph DATOS["Hilos de datos - leen el sistema"]
        COL["collector.rs<br/>1 lectura/segundo, hilo propio"]
        BLK["blocking.rs<br/>acciones puntuales bajo demanda"]
        ICO["icons.rs<br/>cola de iconos"]
    end
    subgraph WIN["src/win/ - fronteras con Windows"]
        SYS["sysproc / process<br/>NtQuerySystemInformation"]
        PDH["pdh / hwinfo / netetw<br/>contadores y ETW"]
        REG["registry / services / shell<br/>registro, servicios, Explorer"]
    end
    SNAP[("Snapshot<br/>foto inmutable<br/>canal de 1 slot")]
    COL -->|NtQuerySystemInformation| SYS
    COL -->|publica| SNAP
    SNAP --> APP
    APP -.->|acciones: terminar, prioridad…| BLK
    BLK --> REG
    PERF -.-> PDH
    PROCS -.-> ICO
    APP -.->|sigue en caliente| LOOK
```

**La regla que ordena todo el diseño:** nada que pueda esperar (registro, procesos, archivos, COM) corre en el hilo de la ventana. La ventana solo dibuja `Snapshot`s; el colector lee el sistema una vez por segundo en su propio hilo y publica una foto inmutable (`AGENTS.md` §5.1).

## 2. Índice por paquetes (se completa con los parciales F2)

| Sección | Paquete | Estado |
| --- | --- | --- |
| §3 | P1 · Arranque y ventana (`main`, `args`, `app`, `rail`, instancia única, elevación) | ⏳ en estudio |
| §4 | P2 · Colector y snapshot (lazo de 1 s, `blocking`, history) | ⏳ en estudio |
| §5 | P3 · Processes e inspector (tabla, acciones, reglas, leaks) | ⏳ en estudio |
| §6 | P4 · Performance, gráficos y sensores (PDH, motion, ETW) | ⏳ en estudio |
| §7 | P5 · Services, acciones, paleta y teclado | ⏳ en estudio |
| §8 | P6 · Tema, estado, iconos e i18n | ⏳ en estudio |
| §9 | Dependencias externas (gpui-kit/rf-gpui, rf-glass, rf-startup, `windows`) | ⏳ en estudio |
| §10 | Persistencia (estado, reglas) y configuración por entorno | ⏳ en estudio |
| §11 | Flujos transversales (arranque, refresco, acción destructiva, cierre) | ⏳ en estudio |
| §12 | Inventario de archivos y responsabilidades | ⏳ en estudio |
| §13 | Riesgos, límites conocidos y no verificado | ⏳ en estudio |

_(Cada sección se llena desde su parcial `docs/trazabilidad/F2-estudio/parciales/P<n>-*.md`, con mapa/flujograma propio y evidencia `archivo:línea`.)_
