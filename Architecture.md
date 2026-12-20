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
| §3 | P1 · Arranque y ventana (`main`, `args`, `app`, `rail`, instancia única, elevación) | ✅ parcial `P1-arranque-ventana.md` |
| §4 | P2 · Colector y snapshot (lazo de 1 s, `blocking`, history) | ✅ parcial `P2-colector-snapshot.md` |
| §5 | P3 · Processes e inspector (tabla, acciones, reglas, leaks) | ✅ parcial `P3-procs-inspector.md` |
| §6 | P4 · Performance, gráficos y sensores (PDH, motion, ETW) | ✅ parcial `P4-perf-graficos.md` |
| §7 | P5 · Services, acciones, paleta y teclado | ✅ parcial `P5-services-acciones.md` |
| §8 | P6 · Tema, estado, iconos e i18n | ✅ parcial `P6-tema-estado-i18n.md` |
| §9 | Dependencias externas (gpui-kit/rf-gpui, rf-glass, rf-startup, `windows`) | ✅ completo (síntesis F2) |
| §10 | Persistencia (estado, reglas) y configuración por entorno | ✅ completo (síntesis F2) |
| §11 | Flujos transversales (arranque, refresco, acción destructiva, cierre) | ✅ completo (síntesis F2) |
| §12 | Inventario de archivos y responsabilidades | ✅ completo (síntesis F2) |
| §13 | Riesgos, límites conocidos y no verificado | ✅ completo (síntesis F2) |

_(Cada sección se llena desde su parcial `docs/trazabilidad/F2-estudio/parciales/P<n>-*.md`, con mapa/flujograma propio y evidencia `archivo:línea`.)_

## 3. P1 · Arranque y ventana

**Fuente:** `docs/trazabilidad/F2-estudio/parciales/P1-arranque-ventana.md`.

```mermaid
flowchart TD
    A["main.rs<br/>orden estricto"] --> B{"¿helper elevado?<br/>src/elevate.rs"}
    B -->|sí| H["correr helper y salir<br/>antes de pipe/ventana"]
    B -->|no| C["--after: esperar ≤5 s a la instancia vieja"]
    C --> D{"single::claim()<br/>pipe por SID"}
    D -->|Shown| X["salir sin ventana<br/>(la vieja se trae al frente)"]
    D -->|First(rx)| W["crear ventana<br/>state::fit en pantalla"]
    D -->|Alone| W
    W --> COL["collector::spawn()"]
    W --> PIPE["escuchar pipe<br/>Shown = traer al frente, restaurar si minimizada"]
```

1. **Orden de arranque estricto:** el helper elevado sale del proceso **antes** de pipe y ventana (`src/main.rs:50-56`); luego `--after` (máx. 5 s), luego instancia única, recién entonces ventana (`src/main.rs:58-68`).
2. **Instancia única por SID:** pipe `\\.\pipe\rustyfiles-hypertask-{sid}` (`src/win/single.rs:74-76`), SID del token igual elevado o no; SDDL solo SYSTEM + el usuario, con integridad media `NW` para que un segundo inicio sin elevar alcance a una instancia administradora.
3. **Fallo de pipe = ventana propia (degradación deliberada):** `Alone` ante `HYPERTASK_MULTI_INSTANCE=1`, sin SID o error distinto de denied/busy (`src/win/single.rs:50-69`); puede duplicar ventana si el error de creación no es denied/busy. Carrera documentada: si la instancia vieja no muere en 5 s, esta arranca igual y puede recibir `Shown` y salir sin ventana (`src/main.rs:61-65`).
4. **Tres caminos de elevación distintos:** reinicio completo con `ShellExecuteW` (sin handle; éxito = retorno >32), helper sin ventana con `ShellExecuteExW + SEE_MASK_NOCLOSEPROCESS` esperando el código de salida, y rechazo del helper sin elevación (`src/elevate.rs:50-54`).
5. **La ventana solo dibuja snapshots** (§4); todo lo demás (elevación, IFEO, hardware, atajo, guardado, services.msc) va por `blocking::run`. Excepciones de una sola vez al crear: `is_elevated()` y `state::load()` pre-ventana.
6. **Primera imagen escalonada:** Blank <150 ms → Skeleton → Stalled ≥10 s, con un único redibujo agendado (`src/app.rs:935-950`); ese `Body` solo llega a Rendimiento (`src/app.rs:1362`).
7. **Colocación segura:** `state::fit` exige ≥120×20 px de franja de título dentro de alguna pantalla o centra 1100×720 (`src/state.rs:138-153`). Rail adaptable: <720 px abajo, <900 px solo iconos (`src/rail.rs:30-38`). **No verificado:** el comentario del rail promete Enter/Espacio pero `rail.rs` no tiene handler de teclado visible (`src/rail.rs:1-3` vs `:88-131`).
8. **Persistencia diferida:** debounce 600 ms en hilo aparte; guardado final al cerrar con espera máx. 400 ms.

## 4. P2 · Colector y snapshot

**Fuente:** `docs/trazabilidad/F2-estudio/parciales/P2-colector-snapshot.md` (lectura de código, sin ejecutar).

Un único hilo `hypertask-collector` lee el sistema y publica `Arc<Snapshot>` inmutables por un canal de capacidad 1; la ventana nunca consulta el sistema (`src/collector.rs:115`, `src/snapshot.rs:1-2`, `src/app.rs:368-390`).

```mermaid
flowchart LR
    T["Pacer<br/>tiers 1s / 5s / sleep<br/>src/collector.rs:37-109"] --> C["collect()<br/>src/collector.rs:247-403"]
    C -->|NtQuerySystemInformation| S1["win/sysproc.rs<br/>1 llamada, buffer 1 MiB"]
    C --> S2["PDH + memoria + ventanas + ETW"]
    C -->|try_send, descarta si lleno| CH[("canal 1 slot")]
    CH --> UI["app.rs: recibe, mete en historial<br/>y aplica a las páginas"]
    C -->|reglas por programa + leaks| C
```

Hallazgos que definen el paquete:

1. **Canal de 1 slot con descarte:** si la ventana se atrasa, el snapshot se tira (`try_send` lleno, `src/collector.rs:138-141`); al recuperarse, la UI salta al dato fresco, nunca reproduce una cola vieja.
2. **Prime tras dormir:** la primera pasada tras Sleep recolecta pero **no publica**, para que la siguiente sea un segundo real y no el promedio de todo el sueño (`src/collector.rs:71-75,98-100`).
3. **Tier Hidden inalcanzable hoy:** `background_need` nace en `false` y nadie lo cambia (`src/collector.rs:171-173,197`); el ritmo oculto de 5 s solo lo ejercitan tests del `Pacer`.
4. **Pausa Ctrl ≠ pausa del colector:** Ctrl ≥300 ms congela las páginas, pero el colector sigue y el historial sigue alimentándose (`src/keys.rs:122-124`, `src/app.rs:371-375`). Obsolescencia visible a los 3 s (`src/statusbar.rs:29-32`), suprimida en pausa y 3 ticks tras despertar.
5. **Identidad por `ProcKey` (PID + FILETIME de creación):** `prev`, caché de rutas y fugas indexan así (`src/collector.rs:157-158`); toda acción verifica la identidad antes de tocar (`src/win/process.rs:99-114`). Excepción documentada: GPU/red/ventanas indexan solo por PID — una reutilización dentro del mismo segundo puede atribuir el dato al proceso nuevo esa pasada.
6. **`blocking::run` es mínimo y sin límites:** un hilo nuevo por llamada, sin pool, timeout ni cancelación; si el hilo no nace, el futuro resuelve `None` (`src/blocking.rs:9-22`). El colector no lo usa: tiene su hilo persistente.
7. **History en memoria:** 3600 puntos × 4 B ≈ 14,4 KiB por serie (CPU, RAM, red, GPU, por disco/núcleo/adaptador); son puntos, no tiempo real, sin persistencia (`src/history.rs:14-15,90-111`).
8. **Resiliencia:** un pánico a media pasada recrea el `Collector` entero (`src/collector.rs:136-148`); las reglas sembradas sobreviven, las series de fugas no.
9. **Aproximaciones declaradas en el código:** eficiencia en Windows 10 se asume por prioridad idle (`src/collector.rs:346-348`); ruta >1024 `u16` → `exe=None` cacheado para siempre y el proceso figura como componente de Windows (`src/win/sysproc.rs:215-223`).

Llamadas clave: `NtQuerySystemInformation(SystemProcessInformation)` en una sola pasada (`src/win/sysproc.rs:106-108`), PDH sin administrador (`src/win/pdh.rs:102-162`), ETW de red solo elevado con sesión `rustyfiles-hypertask-network` (`src/win/netetw.rs:121-124`).

## 5. P3 · Processes e inspector

**Fuente:** `docs/trazabilidad/F2-estudio/parciales/P3-procs-inspector.md`.

```mermaid
flowchart TD
    SNAP["Snapshot del colector"] --> MODEL["model.rs<br/>list / tree DFS / types por exe"]
    MODEL --> VIEW["view.rs + table.rs<br/>orden, selección, acciones"]
    VIEW --> SEL{"selected_row()<br/>exactamente 1"}
    SEL -->|sí| INSP["inspector/<br/>detalles bajo demanda"]
    VIEW -->|"terminar / prioridad / efficiency<br/>vía blocking::run"| WIN["win/process.rs<br/>chequeo PID+FILETIME"]
```

1. **Tres vistas puras y testeables sin ventana** (`src/procs/model.rs:323-523`): List plana; Tree iterativo DFS con guarda anti-reutilización de PID; Types agrupando por exe en minúsculas con sumas (CPU/GPU capados a 100) en secciones App/Background/Windows. Un grupo de un solo proceso ni siquiera es grupo: es su fila renombrada.
2. **Ordenación total:** primaria por columna (primera vez en columna nueva = descendente, salvo Nombre), desempate nombre+PID nunca invertido; prioridad ascendente pone primero grupos mixtos/tiempo-real (`None`). Totales de cabecera calculados desde el snapshot.
3. **Selección en dos capas:** gpui-kit aporta solo el cursor de una fila; el conjunto real (anchor + set, Ctrl/Mayús/Ctrl+A, encabezados nunca miembros) es propio (`src/procs/select.rs`, `table.rs:478-516`). `selected_row()` abre o cierra media docena de acciones según haya exactamente 1.
4. **Terminar seguro, doble chequeo:** PID 0/4/propio → protegido **antes de abrir**; y FILETIME exacto contra el snapshot o `Reused` sin tocar nada (`src/win/process.rs:79-114`). En lote, protegidos y fallos se resumen en un solo aviso; el árbol termina hijos antes que padres.
5. **Prioridad/EcoQoS sin confirmación** — y una observación fina: solo excluyen PID ≤4; HyperTask no se protege a sí mismo ahí (solo al terminar). La eficiencia en Win32 hace **dos llamadas no atómicas** (power throttling + clase Idle): un fallo parcial deja medio cambio aplicado. 5 clases de prioridad, sin tiempo real a propósito.
6. **Inspector de 4 tarjetas** (PC / proceso / grupo / múltiple) según selección, con caída a «This PC» si lo seleccionado murió. Solo Process dispara detalles; Copy details espera si aún está `Loading` y cancela en silencio si el usuario cambió de selección.
7. **Detalles bajo demanda bien blindados:** máx. 3 lecturas en vuelo, paciencia 5 s, 8 atascadas bloquean nuevas, caché cap 64 FIFO, respuesta tardía gana al abandono; la lectura verifica FILETIME exacto y capta 128 KiB (`src/inspector/details.rs`).
8. **Animación FLIP con retención:** un refresco que reordenaría bajo un puntero ocupado fija los rangos y solo cambian los números; fantasmas de 140 ms al desaparecer una fila; sparklines de 30 s cacheados por snapshot.
9. **Leaks conservadores** (10 min de observación): ≥100 000 handles instantáneo, suelo creciente +50 % y +500, ≥25 hijos reales (excluye mismo-programa y `services`/`svchost`), huérfanos idle en grupo ≥5; precedencia handles > hijos > huérfanos, un solo ⚠ por fila. Los huérfanos se agrupan por ruta exacta sin normalizar caso.
10. **Connections es página aparte**, no del inspector: refresco 2 s solo visible; su clave de selección **sin `start_time`** hereda la selección ante un PID reutilizado con los mismos endpoints (observación §13).

## 6. P4 · Performance, gráficos y sensores

**Fuente:** `docs/trazabilidad/F2-estudio/parciales/P4-perf-graficos.md`.

1. **CPU/RAM no vienen de PDH:** CPU total de `GetSystemTimes` restando pasadas; RAM de `GlobalMemoryStatusEx` (instantánea, sin dos muestras). PDH aporta núcleos, discos, NICs, GPU y MHz (`src/win/pdh.rs:122-133`), degradando fino: un contador ausente anula solo su valor; si PDH no abre, ese bloque va a «—» y CPU/RAM siguen.
2. **Tensión doc/código en la primera muestra:** la doc promete «—» sin datos (`src/win/pdh.rs:4-5`), pero los contadores wildcard devuelven vacío en la primera pasada y eso suma 0. **No verificado en vivo.**
3. **Escalas y retención:** solo la red usa 1/2/5×10ⁿ con piso de 1 Mbit/s; el resto, % fijo a 100. La hora retenida son 3600 puntos/dispositivo en memoria (ver H-04/H-08 en §4). Panel abierto a ancho completo (200 px), con su hora diezmada a 1400 px conservando picos y tooltip por segundo (`src/perf.rs:257-280,366`).
4. **Discrepancia de «triángulos»:** `sparkline.rs` y el README dicen triángulos cacheados por muestra, pero el código cachea puntos/segmentos y **reconstruye el `Path` cada frame** (`src/chart/sparkline.rs:55-57,63-85`). Las cifras de CPU del README son históricas y admiten que Balanced supera el presupuesto del 6 %.
5. **`src/motion/**` a medias:** reloj/spring/ease/fade puros; el flujo de gráficos usa su propio reloj (`src/chart/flow.rs`), pero los springs **sí** los usa la animación de filas de Processes (§5.8). No es código muerto completo: es dos relojes conviviendo.
6. **HWInfo de una sola vez** en `blocking::run("hypertask-hardware")` (`src/app.rs:353`), salvo discos, que Sensores re-enumera cada 3 s. Salud guardada con criterio: NVMe solo tras `stornvme` (log page 02h), SATA solo tras `storahci`/`atapi`; USB/RAID/virtuales sin lectura.
7. **Sensores sin driver y con timeout blando:** GPU por `D3DKMTQueryAdapterInfo`, batería por IOCTLs; el timeout de 8 s no corta el hilo colgado, sigue esperando esa lectura (`src/sensors.rs:44-59`).
8. **ETW de red:** sesión de nombre fijo, solo elevado, keywords IPv4|IPv6, excluye tráfico local; se detiene al cerrar y el arranque siguiente limpia el residuo de un crash (`src/win/netetw.rs:103-118`, `src/main.rs:84-88`).

## 7. P5 · Services, acciones, paleta y teclado

**Fuente:** `docs/trazabilidad/F2-estudio/parciales/P5-services-acciones.md`.

1. **Servicios cada 3 s y solo con la pestaña visible** (`src/services.rs:35,222`), con lectura inmediata al abrir. Una sola llamada `EnumServicesStatusExW` sin admin (`src/win/services.rs:163-215`).
2. **Fase 2 con caché:** grupo y tipo de arranque se resuelven después, servicio por servicio, en un hilo aparte; el grupo sale del `-k` de la línea de `svchost.exe` con caída al load order group (`src/win/services.rs:241-269`). Las filas no esperan a la fase 2.
3. **Start/Stop/Restart sin confirmación**, en `blocking::run`; Restart sondea cada 250 ms hasta 30 s. `AccessDenied` suma el consejo de administrador solo si no hay elevación. Éxito = silencio: se ve en el siguiente refresco.
4. **Timeout de lectura de 8 s que no abandona:** se declara «lento» pero sigue esperando la misma lectura para no solapar. Como el «Stalled» compartido llega a los 10 s, antes de la primera carga el error de 8 s lo reemplaza.
5. **`registry.rs` es la única fuente de títulos/atajos/disponibilidad** de comandos de ventana; lo consumen la paleta y los tooltips del rail. Las acciones de página (Start/Stop de un servicio) **no** están en el registro: viven a mano en la paleta — dos sitios que mantener en sincronía.
6. **Ranking de la paleta por puntaje:** coincidencia exacta 1000 > prefijo 800 > palabra 600 > substring 400 > subsecuencia ≤299; PID exacto 900 / prefijo 450; desempate tipo→CPU→título; topes 8/8/6 por tipo y 12 en pantalla (`src/palette/search.rs:192-272`).
7. **Lo que la paleta aún no incluye:** Startup, conexiones, Performance, sensores, ajustes, Propiedades del proceso ni cambio de tipo de arranque de un servicio; y sin abrir antes Servicios, no devuelve servicios.
8. **Teclado:** Ctrl+1..9 (7–9 no-op: hay 6 páginas), Ctrl+Tab/Shift+Tab, Ctrl+F, Ctrl+K, y `/` solo fuera de campos de texto. Delete y familia solo en Processes con contexto `Procesos && !Input`. Esc por capas (texto → foco → selección → panel), con `panel_open:false` fijo en Servicios/Startup.
9. **Shortcut global vía `.lnk` en el Start Menu:** guarda por nombre de archivo destino (`hypertask.exe`), nunca pisa el de otra app; `repair()` al arrancar repunta a la copia actual. La sonda de «tecla tomada» no ve las de otros `.lnk`.
10. **Startup ya está construido** sobre `rf-startup` (dependencia git externa): lee solo al abrir la pestaña y activa/desactiva escribiendo `StartupApproved` sin borrar. Pendiente real: lo que no tiene interruptor (RunOnce/políticas), máquina sin admin y textos fijos en inglés fuera de i18n.

## 8. P6 · Tema, estado, iconos e i18n

**Fuente:** `docs/trazabilidad/F2-estudio/parciales/P6-tema-estado-i18n.md`.

1. **Tema con precedencia cerrada:** paleta de rustyfiles (`settings.toml`: light/dark/black/system) → acento propio > acento de Windows > default Fluent → override sin Mica → carpeta de tema al final (`src/look/resolve.rs:61-95`). `--theme` solo aplica si **no existe** `settings.toml` (`src/main.rs:57`). Un watcher de ~2 s en hilo propio recarga; si el archivo está **roto** conserva el look anterior (no parpadea), si **falta** vuelve al default.
2. **HyperGlass** (`rf-glass`, dependencia externa): arranca sobre Mica y solo al reportar `Running` la ventana vuelve transparente; en Windows 10 **nunca** arranca (sin Mica, todo opaco). El comentario «Mica desde build 22000» (`src/look/resolve.rs:16`) está desactualizado frente a la guarda real.
3. **No hay `state.toml`:** el estado es `state.json` en `%LOCALAPPDATA%\HyperTask` (o junto a `RUSTYFILES_CONFIG_DIR` en pruebas), parseado **por campo** — un campo corrupto cuesta solo ese campo (`src/state.rs:44-84`). Los comentarios que dicen `state.toml` en `src/rules.rs:5,145` son texto viejo. Escritura: debounce 600 ms + `blocking::run`, atómica (tmp + rename); al cerrar, espera máx. 400 ms.
4. **Reglas por app** (`rules.toml`, clave = nombre de exe en minúsculas): el colector las aplica (prioridad → eficiencia, con reintentos espaciados 1/30 pasadas y log único); borrar una regla **no deshace** lo ya aplicado a procesos en marcha. Si el archivo está roto, estado `Broken`: no se aplica nada y ningún guardado lo pisa hasta arreglo manual — asimetría deliberada frente al estado JSON tolerante.
5. **Iconos:** un worker único con COM STA; la caché marca «pedido» antes de encolar (una petición por ruta); rutas no locales (UNC, `\\?\`) **jamás se abren** (NTLM/admin) — icono genérico (`src/icons.rs:32-74`).
6. **i18n:** fallback idioma → inglés → clave; ids FNV-1a por clave en `locales/_source.json`; en v0.3.0: `ru-RU` completo (174), `vi-VN`/`zh-Hans`/`zh-Hant` parciales (125) de 331 claves. El test cruzado exige biyección `text.rs`↔`i18n_en.rs` y placeholders por locale, pero **solo escanea `src/text.rs`**.
7. **`empty::layout` es pura** (150 ms → skeleton; 10 s → «sin responder aún»; con error y datos viejos conserva las filas con franja y retry). Asimetría detectada: Servicios pasa su error real, pero Processes/NNow pasan `error: None` fijo — ahí el estado `Failed` es inalcanzable.
8. **`filelock` (Restart Manager):** sesiones por grupos de 400, un grupo rechazado se parte a la mitad, topes de **12 000 archivos / 15 s**, junctions y symlinks internos nunca se siguen.
9. **`replace` (IFEO `taskmgr.exe`):** guardas fuertes — nunca pisa un `Debugger` ajeno vivo, resuelve `%VAR%` antes de declarar un destino muerto, escribe solo elevado vía helper y al restaurar borra hasta la clave si quedó vacía.

## 9. Dependencias externas

De `Cargo.toml` (v0.3.0):

| Dependencia | Qué es | Riesgo/nota |
| --- | --- | --- |
| `gpui-kit = 1.0.0` + `rf-gpui` (fork, parcheado) | El kit GPUI que usa rustyfiles: tabla, temas, controles | La selección de filas y el scroll dependen de sus eventos; su código **no** se estudió aquí (P3 §12) |
| `rf-glass` (git `rustyfiles`, rev fijada) | Motor de vidrio en vivo sin GPUI | Solo arranca sobre Mica (Win11); en Win10 no aplica (§8.2) |
| `rf-startup` (git `rustyfiles`, rev fijada) | Lectura/escritura de entradas de arranque compartida con rustyfiles | Ya construido de punta a punta (§7.10); es dependencia git, no de crates.io |
| `windows 0.62` (features amplias) | Las APIs de Windows (`win/`) | Compila para x64 y ARM64; lo x64-only debe llevar `cfg` |
| `serde`, `toml`, `image`, `futures`, `anyhow`, `log`/`env_logger` | Serialización, imágenes, async, logs | i18n usa el formato de locales de rustyfiles (§8.6) |

**Observación operativa:** las dos dependencias git (rustyfiles) son justamente el punto que se colgó al descargar en esta PC (§13.1).

## 10. Persistencia y configuración por entorno

| Archivo | Qué guarda | Dónde |
| --- | --- | --- |
| `state.json` | Ventana (lugar/tamaño), página, rail, vista/sort/columnas de Processes, inspector abierto/ancho | `%LOCALAPPDATA%\HyperTask\` (o junto a `RUSTYFILES_CONFIG_DIR` en pruebas) |
| `rules.toml` | Reglas por app: prioridad y «siempre efficiency» | `%APPDATA%\hypertask\` o `$HYPERTASK_CONFIG_DIR` |

Variables del proceso (ver `.env.example`): `RUSTYFILES_CONFIG_DIR` y `HYPERTASK_CONFIG_DIR` (config aislada de pruebas — **obligatorias al probar**), `HYPERTASK_CHART_MODE`, `HYPERTASK_NOW_STRIP`, `HYPERTASK_SPARKLINES`, `HYPERTASK_MULTI_INSTANCE=1` (salta la instancia única), `RUST_LOG`.

## 11. Flujos transversales

```mermaid
sequenceDiagram
    participant U as Ventana (UI)
    participant C as Colector (1s)
    participant W as Windows (sysproc/PDH)
    loop cada segundo
        C->>W: NtQuerySystemInformation + PDH + ETW
        C->>U: Arc<Snapshot> (descarta si UI atrasada)
        U->>U: historial + redibujo desde el snapshot
    end
    U->>U: acción del usuario (terminar, prioridad…)
    U->>W: blocking::run (hilo nuevo, chequeo PID+FILETIME)
```

- **Arranque:** §3 (helper → `--after` → instancia única → ventana → colector).
- **Refresco:** §4 (pasada de 1 s → canal de 1 slot → historial → páginas; en pausa Ctrl, las páginas no reciben nada pero el historial sí).
- **Acción destructiva (terminar):** confirmación → `blocking::run` → doble chequeo de identidad (§5.4) → resultado resumido en un aviso.
- **Cierre:** se detiene la sesión ETW (`src/main.rs:84-88`), se guarda el estado con espera máx. 400 ms (§3.8) y el hilo colector termina al soltarse el receptor.

## 12. Inventario de archivos y responsabilidades

| Archivo(s) | Responsabilidad |
| --- | --- |
| `src/main.rs`, `src/args.rs` | Arranque, flags, orden de salida (§3) |
| `src/app.rs`, `src/rail.rs`, `src/statusbar.rs` | La ventana: páginas, rail, barra, cableado (§3) |
| `src/collector.rs`, `src/snapshot.rs`, `src/blocking.rs`, `src/history.rs` | Datos: colector, tipos, hilo puntual, series (§4) |
| `src/procs/**`, `src/inspector/**` | Tabla de procesos y drawer de detalle (§5) |
| `src/perf.rs`, `src/chart/**`, `src/motion/**`, `src/sensors.rs` | Rendimiento, gráficos, animación, sensores (§6) |
| `src/services.rs`, `src/registry.rs`, `src/palette/**`, `src/keys.rs`, `src/startup.rs` | Servicios, acciones, paleta, teclado, arranque (§7) |
| `src/shortcut.rs`, `src/connections.rs`, `src/leaks.rs`, `src/rules.rs`, `src/empty.rs`, `src/format.rs`, `src/elevate.rs` | Atajo global, conexiones, fugas, reglas, estados vacíos, formato, helper (§5, §7, §8) |
| `src/look/**`, `src/glass.rs`, `src/state.rs`, `src/icons.rs`, `src/text.rs`, `src/i18n*.rs` | Tema, vidrio, estado, iconos, textos (§8) |
| `src/win/**` | Todo lo que toca Windows, aislado por tema (sysproc, pdh, process, services, shell, netetw, hwinfo, sensors, appinfo, icons, filelock, registry, replace, shortcut, startup, single, elevate) |
| `locales/` | Textos por idioma (formato rustyfiles) |
| `build.rs`, `hypertask.rc` | Icono y recurso de versión |

## 13. Riesgos, límites conocidos y no verificado

1. **Build local no verificado (bloqueante para declarar «estable y seguro»):** ningún `cargo build/test/clippy` completó en esta PC; el `fetch` de las dependencias git se cortó por timeout (180 s) en `Updating git repository …/rustyfiles` el 2026-12-20, y había otro `cargo build` ajeno en curso. Todo este documento es lectura de código. → `ESTADO-para-retomar.md`.
2. **Infra de descarga:** las dependencias git (`rf-gpui`, `rf-glass`, `rf-startup`) hacen que sin red —o con ella lenta— no haya build posible; `-Offline` falla rápido y claro si falta caché.
3. **Primera muestra PDH:** doc y código discrepan (§6.2); sin ejecución no se sabe qué se ve realmente el primer segundo.
4. **Dos relojes de animación** (§6.5): el flujo de gráficos no usa `motion`;unificarlos es candidato a cambio futuro, no un defecto visible.
5. **`sparkline` reconstruye el `Path` cada frame** (§6.4) contra lo que dice el README; el presupuesto de CPU en modo Balanced ya se rompía según las propias cifras históricas del README.
6. **Eficiencia en Win32 no atómica** (§5.5): throttling + clase Idle en dos llamadas; un fallo a medias deja cambio parcial. Y prioridad/efficiency no excluyen a HyperTask mismo (solo Terminar lo hace).
7. **Selección heredada en Connections** ante PID reutilizado (§5.10): clave sin `start_time`.
8. **Estados `Failed` inalcanzables en Processes/Now** por `error: None` fijo (§8.7): reciben skeleton/stalled pero nunca la franja de error con retry.
9. **Comentarios desactualizados:** «Mica desde 22000» (`src/look/resolve.rs:16`), `state.toml` en `src/rules.rs:5,145`, y la promesa de teclado del rail sin handler visible (§3.7).
10. **Textos fuera de i18n** en `win/startup.rs` y `win/services.rs` (§7.10): quedan en inglés o sin traducir en otros idiomas.
11. **No verificado en ejecución (todo el estudio):** comportamiento real de cada llamada Windows en esta máquina (PDH, ETW sin elevar, EcoQoS en Win10/11), layout `SYSTEM_PROCESS_INFORMATION` en x64/ARM64, carreras PID en vivo, y el interior de `gpui-kit`/`rf-glass` (dependencias externas leídas solo por sus interfaces).

