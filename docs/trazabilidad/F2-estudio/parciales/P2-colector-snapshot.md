# P2 · Colector y snapshot — estudio de código

Alcance: solo lectura de código, sin compilar ni ejecutar (por encargo). Toda afirmación lleva
evidencia `archivo:línea`. Regla de fondo del repo: nada de llamadas al sistema en el hilo de la
ventana; todo va al colector (1 s, hilo propio) o a `crate::blocking::run`, y la ventana solo
dibuja un `Snapshot` (`AGENTS.md:48-49`, `src/collector.rs:1-3`, `src/snapshot.rs:1-2`).

## 1) Propósito del paquete

Separar la lectura del sistema de la ventana. Un único hilo de fondo (`hypertask-collector`)
lee procesos, CPU, memoria, dispositivos (PDH), ventanas propias y red por proceso (ETW solo
elevado) una vez por intervalo, calcula tasas comparando con la pasada anterior y publica un
`Snapshot` inmutable por un canal de capacidad 1 (`src/collector.rs:1-3`, `src/collector.rs:114-121`,
`src/snapshot.rs:1-2`). La UI consume `Arc<Snapshot>` y nunca consulta el sistema
(`src/snapshot.rs:1-2`, `src/app.rs:368-390`). Las lecturas puntuales lentas que no son del ciclo
(servicios, detalles de un proceso, registro, etc.) van por `blocking::run` (§5).

Además, el colector es el único sitio del ciclo que *actúa* sobre procesos: aplica las reglas
por programa recordadas (prioridad/eficiencia) en cada pasada (`src/collector.rs:204-245`,
`src/collector.rs:379`) y adjunta la marca de posible fuga (`leak`) calculada por
`crate::leaks::LeakWatch` (`src/collector.rs:381-386`, `src/leaks.rs:141-159`).

## 2) Componentes

| Archivo | Rol |
|---|---|
| `src/collector.rs:1-563` | Hilo colector, máquina de estados de ritmo (`Tier`/`Pacer`/`Step`, `src/collector.rs:37-109`), `Collector` con caché entre pasadas (`prev`, `paths`, `descriptions`, `prev_system`, `buf`, `counters`, `leaks`, `rules`, `src/collector.rs:156-180`) y `collect()` (`src/collector.rs:247-403`). |
| `src/snapshot.rs:1-110` | Tipos inmutables que cruzan a la UI: `ProcInfo` (`src/snapshot.rs:13-54`), `ProcKey` (`src/snapshot.rs:81-84`), `LeakKind` (`src/snapshot.rs:59-68`), `Snapshot` (`src/snapshot.rs:87-110`). |
| `src/blocking.rs:1-22` | `run()`: ejecuta una llamada bloqueante en un hilo nuevo con nombre y devuelve el resultado como futuro oneshot. No se usa dentro del colector; es la vía para el resto de la app (§5). |
| `src/history.rs:1-350` | Serie en memoria, lado UI, de la última hora por dispositivo: `History` (`VecDeque<f32>`, `src/history.rs:20-58`) y `Histories` (`src/history.rs:90-160`). Alimenta las gráficas de minuto/hora (§6). |
| `src/win/sysproc.rs:1-339` | Lectura de procesos en una sola llamada (`NtQuerySystemInformation`), tiempos de sistema, memoria, commit/caché, uptime y ruta del ejecutable (`src/win/sysproc.rs:1-4`). |
| `src/win/process.rs:1-676` | Acciones sobre procesos con comprobación de identidad (`ProcKey`): terminar, prioridad, eficiencia, detalles (línea de comando y propietario) (`src/win/process.rs:1-2`, `src/win/process.rs:284-313`). Lo usa el colector solo para reglas (`src/collector.rs:221,226`) y para leer eficiencia (`src/collector.rs:348`); el resto lo invocan las páginas vía `blocking::run`. |
| `src/win/pdh.rs` (importado por el colector, `src/collector.rs:16`) | Contadores de rendimiento PDH: discos, red, GPU, núcleos, frecuencia. Un query por colector (`src/win/pdh.rs:1-5`, `src/win/pdh.rs:102-162`). |
| `src/win/appinfo.rs` (íd.) | `window_pids()` / `own_window_shown()` (EnumWindows), `file_description()` (recurso de versión) e `is_windows_component()` (`src/win/appinfo.rs:1-3`). |
| `src/win/netetw.rs` (íd.) | Tráfico de red por proceso vía sesión ETW, solo elevado (`src/win/netetw.rs:1-7`, `src/collector.rs:193-196`). |
| `src/leaks.rs` (íd.) | Detección de fugas por observación entre pasadas; el colector le pasa una fila `Obs` por proceso (`src/collector.rs:329-337`). |
| `src/rules.rs` (íd.) | `RuleBook` y el traspaso de reglas guardadas al colector por un slot `Arc<Mutex<...>>` (`src/rules.rs:207-230`, `src/collector.rs:176-177,211-213`). |

Consumidor principal del `Snapshot`: `src/app.rs:368-390` (lo recibe, lo mete en historial y,
si no está en pausa, lo aplica a la vista de procesos y guarda `last`). El tick de obsolescencia
vive en `src/app.rs:392-424`; la pausa por Ctrl, en `src/app.rs:570-589` + `src/keys.rs:122-196`.

## 3) El lazo de 1 segundo, paso a paso

### Arranque y canal

- `collector::spawn()` crea un canal `futures::channel::mpsc` de capacidad **1**
  (`src/collector.rs:115`) y lanza un hilo nombrado `hypertask-collector`
  (`src/collector.rs:119-121`). El receptor que devuelve queda en manos de la ventana
  (`src/app.rs:368`).
- Si el receptor se suelta, el hilo termina: un error de envío que no sea «lleno» hace `break`
  (`src/collector.rs:138-142`); el comentario de `spawn` lo declara (`src/collector.rs:111-114`)
  y el consumidor rompe su lazo al detectar que la vista murió (`src/app.rs:383-385`).

### Ritmo: tiers, Pacer y Prime

- Ritmos: visible = 1 s (`src/collector.rs:19`), oculto con necesidad de fondo = 5 s
  (`src/collector.rs:21`), sondeo de despertar = 1 s (`src/collector.rs:24`), gracia al arrancar
  = 5 s (`src/collector.rs:27`).
- `Tier::choose(window_shown, background_need)`: visible si la ventana se muestra; oculto si hay
  necesidad de fondo; dormir si no (`src/collector.rs:49-55`).
- `Pacer::step()` es una máquina de estados pura y testeada sin ventana ni reloj
  (`src/collector.rs:77-83`): en gracia de arranque la ventana «cuenta como mostrada»
  (`src/collector.rs:90`); si el tier es Sleep marca `slept=true` y espera `WAKE_POLL`
  (`src/collector.rs:91-94`); la primera pasada es `Collect` (`src/collector.rs:95-97`); tras
  dormir, la primera pasada es `Prime` (`src/collector.rs:98-100`); en caso contrario espera
  hasta `last + interval`, recortando la espera a `WAKE_POLL` para no despertarse tarde
  (`src/collector.rs:101-102`).
- `Prime` **sí recolecta pero no publica** (`src/collector.rs:71-75`, `src/collector.rs:133-134`,
  `src/collector.rs:143`): sirve para que los contadores (totales de sistema, PDH, totales por
  proceso) tengan una base fresca y la siguiente pasada sea un segundo real en vez de un promedio
  de todo el sueño.
- `ASLEEP` (atómico) se publica en cada vuelta (`src/collector.rs:31,127`): vale `true` solo si
  el paso es `Wait` y hubo sueño. Lo lee la ventana para no redibujar alarmando por datos que
  nadie está esperando (`src/collector.rs:29-35`, `src/app.rs:401-406`).
- Hecho relevante: `background_need` se inicializa a `false` (`src/collector.rs:197`) y **no se
  asigna en ningún otro sitio** (solo se lee en `src/collector.rs:126`); el propio campo lo
  reconoce: «Nothing does yet» (`src/collector.rs:171-173`). Hoy el tier Hidden (5 s) es
  inalcanzable en producción; solo lo ejercitan los tests del `Pacer`
  (`src/collector.rs:470-487`).

### Una pasada `collect()` en orden

Todo corre en el hilo del colector; nada toca el hilo de la ventana:

1. Lista de procesos: `sysproc::processes(&mut self.buf)`; si falla, se registra y se sigue con
   lista vacía (`src/collector.rs:249-255`). El buffer `u64` se conserva entre pasadas para no
   realocar ~700 KB por segundo (`src/win/sysproc.rs:97-102`).
2. Tiempos de sistema (`GetSystemTimes`) (`src/collector.rs:256`), memoria física
   (`src/collector.rs:257`), dispositivos PDH (`src/collector.rs:258`), commit/caché
   (`src/collector.rs:259`), PIDs con ventana (`src/collector.rs:260`) y, solo si ETW arrancó,
   tráfico de red acumulado (`src/collector.rs:261`).
3. Intervalo entre pasadas `secs`: tiempo desde la última pasada, descartado si ≤ 0,05 s
   (`src/collector.rs:265-270`). Se usa para las tasas de E/S y red, no para la CPU.
4. Carga total de CPU: con el kernel incluyendo idle, `machine = Δ(kernel+user)` y
   `busy = machine − Δidle`, todo con `saturating_sub`; sin pasada anterior, `0`
   (`src/collector.rs:274-281`). El tanto por ciento por proceso es su Δtick / `machine`,
   clamp 0–100 (`src/collector.rs:282-288`).
5. Por proceso: diferencia contra `prev` indexado por `ProcKey` (PID + hora de creación) con
   `saturating_sub`; si no estaba, ceros (`src/collector.rs:296-311`). Ruta del ejecutable: una
   sola vez por proceso (`paths`, `src/collector.rs:313-320`); PID ≤ 4 no tiene ejecutable
   (`src/collector.rs:313-314`). Descripción: una vez por programa (`descriptions`,
   `src/collector.rs:321-326`). Componente de Windows por ruta (`src/collector.rs:328`).
   Eficiencia: solo si `base_priority == 4` y PID > 4 se abre el proceso a consultar EcoQoS
   (`src/collector.rs:346-348`). GPU desde PDH por PID (`src/collector.rs:356`); red por proceso
   solo si ETW activo (`src/collector.rs:357-360`); el PID 0 (Idle) fuerza CPU 0
   (`src/collector.rs:352-354`).
6. Poda de cachés: `paths` y `descriptions` retienen solo lo que sigue vivo
   (`src/collector.rs:374-377`) y `prev` se sustituye por el mapa de esta pasada
   (`src/collector.rs:378`).
7. Reglas por programa (`src/collector.rs:379`) y detección de fugas; si hay hallazgos se
   escriben en `ProcInfo.leak` (`src/collector.rs:381-386`).
8. Se construye el `Snapshot` con `taken = now` (el `Instant` capturado a mitad de pasada,
   `src/collector.rs:265,389`) y `collect_ms` = duración de la pasada
   (`src/collector.rs:401`).

### Publicación si la ventana se atrasa (canal de 1 slot)

- El envío es `tx.try_send(Arc::new(snap))`: sin bloquear. Si está lleno, se descarta el snapshot
  y se anota en debug «UI is behind, snapshot dropped» (`src/collector.rs:138-141`). Al ser
  capacidad 1, al recuperarse la UI siempre salta al dato más fresco en vez de reproducir una
  cola vieja (`src/collector.rs:111-114`).
- El receptor consume con `snapshots.next().await` (`src/app.rs:370`): cada snapshot recibido
  entra **siempre** en el historial, también en pausa (`src/app.rs:371-375`).

### Pausas (Ctrl y «Freeze all»): pausa la vista, no el colector

- Mantener Ctrl ≥ 300 ms (`src/keys.rs:122-124`) sin pulsar otra tecla pausa las páginas
  (`src/keys.rs:150-187`, `src/app.rs:570-585`); soltar Ctrl reanuda si no hay «Freeze all»
  (`src/app.rs:586-588`). Un atajo rápido (Ctrl+tecla) no pausa (`src/keys.rs:173-176`,
  `src/app.rs:456-457`). Perder el foco también reanuda (`src/keys.rs:189-195`,
  `src/app.rs:450-455`).
- «Freeze all» es una pausa del usuario que solo termina al volver a pulsarlo
  (`src/app.rs:546-554`).
- En pausa, el colector **sigue recolectando y publicando**: la ventana mete el snapshot en el
  historial pero no lo aplica a las páginas ni actualiza `last` (`src/app.rs:371-378`); el campo
  lo declara: «the histories keep being fed» (`src/app.rs:235-236`). Al reanudar, las gráficas se
  reconstruyen y el siguiente snapshot llega como mucho en ~1 s (`src/app.rs:546-547`,
  `src/app.rs:562-565`).

### Marcas de tiempo y obsolescencia (3 s)

- `Snapshot.taken` es un `Instant` de la pasada en curso (`src/collector.rs:265,389`, tipo en
  `src/snapshot.rs:88`); `ProcInfo.start_time` es un FILETIME (ticks de 100 ns desde 1601)
  (`src/snapshot.rs:27-29`).
- Obsolescencia: `is_stale(age) = age > INTERVAL * 3`, es decir **> 3 s** sin snapshot nuevo
  (`src/statusbar.rs:29-32`). La ventana despierta cada 1 s solo para esto y solo redibuja si el
  dato es viejo y no está en pausa (`src/app.rs:392-423`); suprime el aviso en pausa porque el
  dato viejo es intencionado (`src/statusbar.rs:34-39`, `src/app.rs:408-410`) y durante 3 ticks
  tras despertar del sueño (`src/app.rs:394-406`). El texto de la barra muestra la edad solo si
  es obsoleto y no hay pausa (`src/statusbar.rs:36-39,63`).

### Resiliencia

- Cada pasada va envuelta en `catch_unwind`: si una pasada entra en pánico, se registra el error
  y se recrea el `Collector` entero (cachés, contadores PDH, ETW, fugas) con un canal de reglas
  nuevo sembrado de lo guardado (`src/collector.rs:136-148`, `src/collector.rs:183-202`,
  `src/rules.rs:212-215`). El ritmo se anota con la hora de *inicio* de la pasada
  (`src/collector.rs:149`), así que una pasada más lenta que el intervalo provoca la siguiente
  publicación sin espera extra.

## 4) Estructura `Snapshot` y derivados

### `Snapshot` (`src/snapshot.rs:87-110`) — quién llena / quién consume

| Campo | Llena | Consume |
|---|---|---|
| `taken: Instant` | Colector, mitad de pasada (`src/collector.rs:389`) | Obsolescencia 3 s (`src/statusbar.rs:63`, `src/app.rs:414`) |
| `procs: Vec<ProcInfo>` | Bucle por proceso (`src/collector.rs:338-372`) | Vista de procesos (`src/app.rs:376`); conteo en barra (`src/statusbar.rs:59`) |
| `threads` / `handles` | Sumas saturantes de la pasada (`src/collector.rs:300-301,391-392`) | Barra de estado (`src/statusbar.rs:60-61`) |
| `net_per_process: bool` | `self.net` (ETW arrancó) (`src/collector.rs:393`) | Columna Red de la tabla (`src/procs/table.rs:557`) |
| `cpu_total: f32` | `share(busy)` (`src/collector.rs:394`) | Historial (`src/history.rs:124`) y gráficas vía historial |
| `mem_used` / `mem_total` | `GlobalMemoryStatusEx` (`src/collector.rs:395-396`) | Historial % memoria (`src/history.rs:125-127`); total en tabla (`src/procs/table.rs:383`) |
| `devices: DeviceLoad` | `Counters::sample()` PDH (`src/collector.rs:397`) | Historial y paneles (`src/history.rs:128-159`, `src/perf.rs:175-188`); GPU por proceso y `cpu_mhz` en tiras (`src/procs/strip.rs:190`, `src/collector.rs:356`) |
| `mem_committed: Option<(u64,u64)>` | `GetPerformanceInfo` (`src/collector.rs:398`) | Panel de rendimiento (`src/perf.rs:185-186`) |
| `mem_cached: Option<u64>` | Íd. (`src/collector.rs:399`) | Panel de rendimiento (`src/perf.rs:188`) |
| `uptime_secs` | `GetTickCount64` (`src/collector.rs:400`) | Barra (`src/statusbar.rs:62`) y panel (`src/perf.rs:176`) |
| `collect_ms` | Duración de la pasada, clamp `u32` (`src/collector.rs:401`) | Barra: coste de la pasada y uso propio (`src/statusbar.rs:40-47`) |

### `ProcInfo` (`src/snapshot.rs:13-54`) — quién llena / quién consume

Llena el colector en `src/collector.rs:338-372` (más `leak` a posteriori,
`src/collector.rs:381-386`). Consumen la tabla/modelo de procesos, el inspector, la tira
«Now», el detector de tendencias y la barra (uso propio buscando el PID de HyperTask,
`src/statusbar.rs:40`). Campos: `pid`, `parent`, `name`, `exe: Option<Arc<PathBuf>>`,
`description: Option<Arc<str>>`, `efficiency`, `has_window`, `windows_component`,
`start_time`, `cpu` (% de máquina, 0–100), `memory` (working set privado), `io_bps` /
`io_read_bps` / `io_write_bps`, `gpu`, `net_bps: Option<u64>` (`None` sin elevar, «no inventar
ceros», `src/snapshot.rs:38-39`), `handles`, `page_faults`, `private_bytes`, `pagefile_bytes`,
`threads`, `base_priority`, `leak: Option<LeakKind>` (definiciones en `src/snapshot.rs:14-53`).
Los contadores anchos se recogen ahora para que pasos posteriores (columnas opcionales,
inspector, fugas) no añadan llamadas (`src/snapshot.rs:9-10`) — de ahí el `#[allow(dead_code)]`
(`src/snapshot.rs:11`).

### `RawProc` (`src/win/sysproc.rs:21-46`)

Es el derivado interno entre `NtQuerySystemInformation` y `ProcInfo`: iguala `create_time`,
`cpu_time` (usuario+kernel), `private_ws`, `read_bytes`/`write_bytes`, `threads`, `handles`,
`page_faults`, `private_bytes`, `pagefile_bytes`, `base_priority` (relleno en
`src/win/sysproc.rs:136-151`).

## 5) `blocking::run`: mecanismos, límites, qué corre y qué nunca

- Mecanismo completo en 22 líneas (`src/blocking.rs:1-22`): crea un `oneshot` por llamada,
  lanza **un hilo nuevo por llamada** con el nombre dado (`thread::Builder::new().name(name)`,
  `src/blocking.rs:15-17`), ejecuta la clausura en ese hilo y envía el resultado; el futuro
  devuelve `rx.await.ok()` → `Option<T>` (`src/blocking.rs:21`). El documento del módulo: una
  llamada colgada retiene solo su propio hilo (`src/blocking.rs:1-2`).
- Límites **explícitos en el código**: ninguno sobre concurrencia (sin pool ni semáforo; cada
  `run` = un hilo del SO), sin timeout y sin cancelación: si la clausura no vuelve, el hilo
  queda ocupado y el futuro nunca se resuelve. Si el hilo no puede nacer, se registra el error
  y el futuro resuelve a `None` porque el transmisor se suelta (`src/blocking.rs:14-21`). El
  envío ignora su error (`let _ = tx.send(f())`), así que quien lanza y suelta el futuro
  (fire-and-forget, p. ej. `src/app.rs:842`, `src/procs/view.rs:766`) no detiene el trabajo.
  Requisitos de tipos: `T: Send + 'static`, `F: FnOnce() -> T + Send + 'static`
  (`src/blocking.rs:9-13`).
- Qué corre ahí (con nombre de hilo por tarea, todo fuera del hilo de ventana): lectura del
  atajo de Inicio y del reemplazo IFEO y HW al arrancar (`src/app.rs:326-353`), guardar estado
  (`src/app.rs:880`), elevar y reemplazar Task Manager (`src/app.rs:1018,1064,1114`), detalles
  de proceso (`src/procs/view.rs:415`, cuyo contrato lo exige: `src/win/process.rs:299-301`),
  eficiencia/prioridad/terminar en lote (`src/procs/view.rs:654,679,939`), lecturas de
  servicios/startup/conexiones/sensores (`src/services.rs:291,333,490,517`,
  `src/startup.rs:383,462`, `src/connections.rs:308`, `src/sensors.rs:44`), abrir servicios
  (`src/app.rs:842`).
- Qué nunca: el propio ciclo del colector no usa `blocking::run` — tiene su hilo persistente
  (`src/collector.rs:119-152`). Y por la regla del repo, ninguna llamada al sistema puede correr
  en el hilo de la ventana ni en `render`/manejadores (`AGENTS.md:48`): o colector respondiendo
  cada segundo, o `blocking::run` puntual.

## 6) History: qué guarda, ventanas, memoria

- Propósito: la última hora de cada métrica, un punto por pasada del colector, guardada del lado
  de la UI para que ninguna gráfica recalcule (`src/history.rs:1-2`).
- Ventanas: `POINTS = 60` puntos (1 minuto a 1 snapshot/s) para tarjetas y paneles colapsados, y
  `RETAINED = 3600` (1 hora) por dispositivo para el panel expandido (`src/history.rs:12-15`).
  `reading()` usa el último minuto (`src/history.rs:185-192`); `hour()` copia la serie retenida
  solo para el panel abierto, con su propia escala (`src/history.rs:194-200`). La escala de red
  usa techo «bonito» 1/2/5×10ⁿ sobre el pico de lo dibujado, con suelo de 1 Mbit/s
  (`src/history.rs:17-18`, `src/history.rs:62-72`, `src/history.rs:181`).
- Qué se empuja por snapshot (`Histories::push`, `src/history.rs:123-160`): CPU total; %
  memoria solo si `mem_total > 0`; actividad de cada disco por su número (y se retiran los
  discos que ya no están, `src/history.rs:132-133`); red rx+tx ×8 solo si ambos existen; GPU si
  existe; carga por núcleo (si cambia el número de núcleos, las listas se reinician,
  `src/history.rs:141-147`); rx/tx por adaptador ×8 (los ausentes se retiran,
  `src/history.rs:154-155`); memoria GPU dedicada/compartida sumando adaptadores si hay datos.
- Memoria: cada `History` es un `VecDeque<f32>` acotado a 3600 puntos — al llenarse, cada
  `push` expulsa el más viejo (`src/history.rs:26-31`). 3600 × 4 B = **14,4 KiB de datos por
  serie** (más la sobrecarga del `VecDeque` y su capacidad, no acotada en el código). Series
  vivas: CPU, memoria, red, GPU, GPU dedicada/compartida (6), una por disco, una por núcleo
  lógico y 2 por adaptador de red (`src/history.rs:90-111`). Sin persistencia a disco: vive en
  memoria de la ventana (`src/history.rs:1`), y no guarda marcas de tiempo por punto: asume
  1 punto/segundo (el comentario de `RETAINED` lo formula en segundos,
  `src/history.rs:14-15`).
- Alimentación: la ventana empuja cada snapshot recibido incluso en pausa, así que la pausa no
  abre agujeros (`src/app.rs:371-375`); pero si el colector estuviera en tier Hidden (hoy
  inalcanzable, §3), 3600 puntos a 5 s abarcarían 5 horas, no 1.

## 7) Llamadas a Windows exactas

| Llamada | Parámetros clave | Errores / denegados |
|---|---|---|
| `NtQuerySystemInformation(SystemProcessInformation, buf, bytes, &mut needed)` (`src/win/sysproc.rs:106-108`) | Buffer inicial 1 MiB en `u64` (alineación 8) (`src/win/sysproc.rs:100-102`); bucle ante `STATUS_INFO_LENGTH_MISMATCH`: agranda a `needed + 64 KiB` o el doble (`src/win/sysproc.rs:109-114`). Parseo con comprobación de límites por entrada y por nombre (`src/win/sysproc.rs:124-172`). | Otro estado → `Err` propagado (`src/win/sysproc.rs:115`) → el colector sigue con lista vacía (`src/collector.rs:250-254`). |
| `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid)` + `QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, buf, &mut len)` en `image_path` (`src/win/sysproc.rs:214-217`) | Buffer fijo de 1024 `u16` (`src/win/sysproc.rs:215`); `CloseHandle` siempre tras la consulta (`src/win/sysproc.rs:218-220`). | Sin permiso (elevado/protegido sin elevar) → `None` (`src/win/sysproc.rs:211-212`); ruta más larga que el buffer o vacía → `None` (`src/win/sysproc.rs:221-223`). En el colector el `None` se cachea por proceso y no se reintenta nunca (`src/collector.rs:316-320`). |
| `GetSystemTimes(&mut idle, &mut kernel, &mut user)` (`src/win/sysproc.rs:181`) | Devuelve `(idle, kernel, user)` en ticks (`src/win/sysproc.rs:182`). | Fallo → `None` → CPU total y por proceso a 0 esa pasada (`src/collector.rs:274-280`). |
| `GlobalMemoryStatusEx` (`src/win/sysproc.rs:191`), `GetPerformanceInfo` (`src/win/sysproc.rs:201`), `GetTickCount64` (`src/win/sysproc.rs:208`) | `(total, disponible)`; commit/límite/caché = páginas × `PageSize`; uptime en segundos. | Fallo → `None`; memoria física cae a `(0,0)` con `unwrap_or_default` (`src/collector.rs:257`); commit/caché quedan `None` en el snapshot (`src/collector.rs:398-399`). |
| PDH: `PdhOpenQueryW(null, 0, &mut query)` (`src/win/pdh.rs:106`), `PdhAddEnglishCounterW` por contador (`src/win/pdh.rs:111-120`, rutas en `src/win/pdh.rs:122-133`), `PdhCollectQueryData` (`src/win/pdh.rs:139`), `PdhGetFormattedCounterValue(PDH_FMT_DOUBLE \| extra)` (`src/win/pdh.rs:180-182`), `PdhGetFormattedCounterArrayW` en dos llamadas ante `PDH_MORE_DATA` (`src/win/pdh.rs:195-205`), `PdhCloseQuery` en `Drop` (`src/win/pdh.rs:165-171`) | Sin admin. Primera muestra de tasas: todo `None`/vacío, la UI muestra «—» (`src/win/pdh.rs:4-5`). Topes: 1024 núcleos, 256 NICs, 64 GPUs (`src/win/pdh.rs:282,297,312`). | Query que no abre → `None` → dispositivos a «—» (`src/win/pdh.rs:103-109`); contador ausente (p. ej. sin GPU en VM) → solo ese valor vacío (`src/win/pdh.rs:110-120`); muestra que no recoge → `DeviceLoad::default()` (`src/win/pdh.rs:139-141`). |
| `EnumWindows` + `GetWindowThreadProcessId` (`src/win/appinfo.rs:83,91,106,115`), `IsWindowVisible`/`IsIconic` (`own_window_shown`, `src/win/appinfo.rs:107`), y en `switchable`: `GetWindowTextLengthW`, `GetWindow(GW_OWNER)`, `GetWindowLongPtrW(GWL_EXSTYLE)` con `WS_EX_TOOLWINDOW`, `DwmGetWindowAttribute(DWMWA_CLOAKED)` (`src/win/appinfo.rs:120-139`) | Mismo criterio que Alt+Tab (`src/win/appinfo.rs:75-76`); sin enviar mensajes, un proceso colgado no retiene al colector (`src/win/appinfo.rs:96-97`). | Fallos individuales → la ventana no cuenta como cambiable (`src/win/appinfo.rs:122-139`); `file_description`: `GetFileVersionInfoSizeW/W` + `VerQueryValueW` con fallback de idiomas (`src/win/appinfo.rs:29-72`), sin recurso → `None`. |
| ETW red: `StartTraceW` sesión `rustyfiles-hypertask-network` (`src/win/netetw.rs:21,121-124`), `EnableTraceEx2` proveedor Kernel-Network `{7dd42a49-…}` palabras 0x30 (`src/win/netetw.rs:24,125-136`), hilo con `OpenTraceW` + `ProcessTrace` (`src/win/netetw.rs:141-166`), `ControlTraceW(STOP)` al parar (`src/win/netetw.rs:104-114`) | `FlushTimer = 1` s para casar con el colector (`src/win/netetw.rs:98`); el tráfico local (loopback/entre direcciones propias) se descarta para no superar el total de la máquina (`src/win/netetw.rs:43-55`). | Requiere admin: sin él `start()` devuelve error → red por proceso desactivada y la columna lo dice en vez de ceros (`src/win/netetw.rs:116-124`, `src/collector.rs:193-196`). Sesión fija: se para antes de arrancar por si quedó de un crash (`src/win/netetw.rs:6-7,118`). |
| `OpenProcess` genérico en `open_with(access, false, pid)` (`src/win/process.rs:65-77`); `GetProcessTimes` + `IsProcessCritical` en `check_identity` (`src/win/process.rs:99-114`); `TerminateProcess(h, 1)` (`src/win/process.rs:88`); `SetPriorityClass` (`src/win/process.rs:144,209`); `SetProcessInformation(ProcessPowerThrottling, …)` (`src/win/process.rs:137-144`); `GetProcessInformation(ProcessPowerThrottling)` en `in_efficiency_mode` (`src/win/process.rs:242-253`, con `PROCESS_QUERY_INFORMATION` completo, no limitado, `src/win/process.rs:235-236`); `NtQueryInformationProcess(ProcessCommandLineInformation)` (`src/win/process.rs:321-328`) con tope 128 KiB (`src/win/process.rs:297,335-338`); propietario vía `OpenProcessToken(TOKEN_QUERY)` → `GetTokenInformation(TokenUser)` → `LookupAccountSidW`/`ConvertSidToStringSidW` (`src/win/process.rs:371-405`) | Apertura según acción: terminar = `TERMINATE \| QUERY_LIMITED`; prioridad/eficiencia = `SET_INFORMATION \| QUERY_LIMITED`; leer estado EcoQoS = `QUERY_INFORMATION` (`src/win/process.rs:61-63,122,207,236,303`). | `ERROR_INVALID_PARAMETER` → `Gone`; `ERROR_ACCESS_DENIED` → `AccessDenied`; resto → `Other(mensaje)` (`src/win/process.rs:68-75`). Identidad no probada (fallo de `GetProcessTimes` o FILETIME distinto) → `Reused` (`src/win/process.rs:102-107`); crítico → `Protected` (`src/win/process.rs:108-111`). En eficiencia: leer el estado se niega en Windows 10 (`E_INVALIDARG`) aunque fijarlo funciona → `None` (`src/win/process.rs:231-233`). Elevación actual: `OpenProcessToken` + `GetTokenInformation(TokenElevation)` (`src/win/shell.rs:191-210`). |

## 8) Concurrencia: locks, canales, invariantes

- **Confinamiento al hilo del colector**: todo el estado mutable entre pasadas (`prev`, `paths`,
  `descriptions`, `prev_system`, `buf`, `leaks`, `rules`, contadores PDH) vive dentro del
  `Collector` que no sale de ese hilo (`src/collector.rs:156-180`, `src/collector.rs:121-122`).
  El objeto PDH es `unsafe impl Send` con la condición escrita: solo lo usa el hilo que lo creó
  (`src/win/pdh.rs:99-100`). No hay locks alrededor de ese estado.
- **Canales**: (a) snapshots, `mpsc` capacidad 1 con `try_send` no bloqueante y descarte si
  lleno (`src/collector.rs:115,138-141`); (b) `blocking::run`, un `oneshot` por llamada
  (`src/blocking.rs:14-21`); (c) reglas, no un canal sino un slot `Arc<Mutex<Option<Vec<Rule>>>>`
  compartido de por vida: el menú deja la lista más nueva y el colector la toma una vez por
  pasada; una lista que espera es sustituida, nunca aplicada fuera de orden
  (`src/rules.rs:207-230`, `src/collector.rs:211-213`). Los tres sitios con `Mutex` recuperan el
  interior si está envenenado (`unwrap_or_else(|e| e.into_inner())`): reglas (`src/rules.rs:223,229,234`),
  totales ETW (`src/win/netetw.rs:75,86`).
- **Atómico**: `ASLEEP: AtomicBool` con lecturas/escrituras `Relaxed` (`src/collector.rs:31,33-35,127`).
- **ETW**: el hilo de eventos y el colector comparten `TOTALS: Mutex<Option<HashMap>>`; el
  colector lo drena con `take()` en cada pasada (`src/win/netetw.rs:26-27,68-82,85-87`).
- **Inmutabilidad publicada**: el snapshot se envía como `Arc<Snapshot>` (`src/collector.rs:138`);
  `exe` y `description` son `Arc` compartidos entre procesos y pasadas
  (`src/collector.rs:161-163,317-326`). La ventana solo lee.
- **Invariantes numéricas**: restas con `saturating_sub` en CPU/E-S y en totales de sistema
  (`src/collector.rs:276-277,303-307`); CPU clampada 0–100 y 0 si no hay base (`src/collector.rs:282-288`);
  tasas de E/S anuladas si el intervalo ≤ 0,05 s (`src/collector.rs:266-269,311`); primera pasada sin
  base → todo a 0/`None` en vez de inventar (`src/collector.rs:274-280,308`, `src/win/pdh.rs:4-5`).
- **Invariante de identidad**: ninguna acción sobre un PID se ejecuta sin comprobar que su hora
  de creación sigue siendo la del snapshot (`src/win/process.rs:98-114`); si la comprobación
  falla, se asume reutilización y no se toca nada (`src/win/process.rs:102-107`).

## 9) Casos borde

- **Proceso que muere entre lecturas dentro de una pasada**: la lista viene de una sola llamada,
  pero `image_path` abre el proceso después (`src/collector.rs:318`): si murió, `OpenProcess`
  falla → `exe = None`, y por tanto `windows_component = true` y sin descripción
  (`src/win/appinfo.rs:144-146`, `src/collector.rs:328`). Ese `None` queda cacheado para esa
  `ProcKey` toda su vida (`src/collector.rs:316-320`).
- **PID reutilizado entre snapshot y acción**: al terminar/fijar prioridad/eficiencia se abre el
  proceso y se compara el FILETIME de creación con el del snapshot; si no coincide o no se puede
  leer, `Reused` y no se toca el proceso nuevo (`src/win/process.rs:79-96,99-114,203-216`).
  Si el PID ya no existe, `ERROR_INVALID_PARAMETER` → `Gone` (`src/win/process.rs:68-70`). Hay
  tests dedicados que verifican que un `start_time` falso no termina ni cambia nada
  (`src/win/process.rs:436-440,456-473,518-530`).
- **PID reutilizado entre pasadas del colector**: `prev`, `paths` y fugas se indexan por
  `ProcKey` (PID + creación), así que el proceso nuevo arranca de cero en vez de heredar
  contadores (`src/collector.rs:157-158,296-311,374-378`; `src/leaks.rs:160-161`). `ProcKey` es
  la respuesta estructural al problema (`src/snapshot.rs:79-84`).
- **Pero tres caminos indexan solo por PID**: GPU (`gpu_by_pid`, `src/win/pdh.rs:78-80,320-332`,
  consumido en `src/collector.rs:356`), red ETW (`src/win/netetw.rs:26,85-87`) y `window_pids`
  (`src/win/appinfo.rs:77-94`, `src/collector.rs:343`). Si un PID se reutiliza dentro del mismo
  intervalo, esos tres pueden atribuir el dato al proceso nuevo en esa pasada (ventana de ~1 s);
  no hay identidad fina posible ahí porque las fuentes no la dan.
- **Padre reutilizado**: el padre se descarta si es 0 o el propio PID (`src/win/sysproc.rs:138`);
  el detector de fugas exige además que el padre vivo haya empezado antes que el hijo
  (`src/leaks.rs:171-175`).
- **Nace entre la llamada y el parseo**: el bucle de `NtQuerySystemInformation` deja 64 KiB de
  margen ante `STATUS_INFO_LENGTH_MISMATCH` (`src/win/sysproc.rs:109-114`); si aun así nace tras
  la lista, aparece en la siguiente pasada con tasas a 0 por no estar en `prev`
  (`src/collector.rs:302-309`).
- **Contadores que decrecen** (reset): `saturating_sub` lo convierte en 0 esa pasada, sin
  negativos ni pánico (`src/collector.rs:276-277,303-307`).
- **Eficiencia en Windows 10**: leer EcoQoS devuelve `None` (`src/win/process.rs:231-233`) y el
  colector lo interpreta como «sí» si la prioridad base es idle (`src/collector.rs:346-348`):
  puede mostrar la hoja en procesos que solo están en idle real. Está documentado en el código
  (`src/collector.rs:344-345`), pero es una aproximación.
- **Ruta ejecutable > 1024 `u16`**: `image_path` falla y el `None` se cachea para siempre en esa
  instancia (`src/win/sysproc.rs:215-223`, `src/collector.rs:316-320`) — el proceso se mostrará
  como componente de Windows aunque no lo sea.
- **Respuesta corta o rara del sistema**: el parseo corta el recorrido ante entradas fuera del
  buffer o desalineadas y ante nombres que apuntan fuera (`src/win/sysproc.rs:130,167-169`);
  nombre vacío para procesos sin imagen salvo el Idle, que se sintetiza como «System Idle
  Process» (`src/win/sysproc.rs:163-166`).
- **Pánico a media pasada**: se descarta todo el estado del colector y se recrea
  (`src/collector.rs:144-147`); las series de fugas se pierden y los avisos tardan en volver
  (`src/leaks.rs:141-142`). Las reglas en curso no se pierden porque el slot guardado siembra el
  nuevo colector (`src/rules.rs:212-215`, `src/collector.rs:198`).

## 10) No verificado

Estudio estático: no se compiló ni se ejecutó nada (por encargo), así que quedan sin verificar:

- Que el ciclo de 1 s se sostenga en una máquina real con cientos de procesos (el coste de
  `image_path` inicial por proceso nuevo y de `in_efficiency_mode` por proceso en idle,
  `src/collector.rs:346-348,318`), y que `collect_ms` refleje bien la lentitud en la ventana.
- El comportamiento real de cada llamada de §7 en esta máquina: PDH disponible, ETW con y sin
  elevar, lectura EcoQoS en Windows 10 vs 11, y el layout de `SYSTEM_PROCESS_INFORMATION` en
  x64/ARM64 que afirma el código (`src/win/sysproc.rs:56-58`) y solo cubren tests no ejecutados
  aquí (`src/win/sysproc.rs:230-239`).
- Las ventanas de carrera de §9 (muerte/reutilización entre lecturas) en ejecución: el código
  las trata, pero su frecuencia e impacto visual no se han observado.
- La efectividad de la detección de fugas y de las reglas (fuera del alcance de este paquete;
  aquí solo se constata cómo se alimentan, `src/collector.rs:329-386`).
- Todo lo que vive tras `blocking::run` en las páginas consumidoras más allá de los puntos
  citados: se verificó el mecanismo y sus llamadores, no cada función lanzada.
- La capacidad real del canal `mpsc`(1) de `futures` combinada con el consumidor async de la
  ventana bajo carga sostenida: el código descarta snapshots si la UI se atrasa
  (`src/collector.rs:138-141`), pero el número de descartes en uso real no consta.
