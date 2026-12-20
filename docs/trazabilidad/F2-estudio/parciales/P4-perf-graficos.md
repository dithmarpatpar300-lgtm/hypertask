# P4 · Performance y gráficos — estudio de solo lectura

> Método: lectura de código, sin compilar ni ejecutar (2026-12-20). Toda afirmación lleva
> evidencia `archivo:línea`. Lo no comprobado en vivo se marca **no verificado**.

## 1) Propósito

La página Performance muestra todos los dispositivos a la vez (CPU, memoria, cada disco físico,
red y GPU) en una grilla de paneles, cada uno con su último minuto como gráfico grande; un panel
se abre a todo el ancho con detalle al hacer clic y se cierra con un segundo clic o `Esc`
(`src/perf.rs:1-2`, `src/perf.rs:27-28`, `src/perf.rs:421`, `src/perf.rs:452`). Solo se construye
mientras la página está abierta (`src/perf.rs:2`).

Alrededor de esa página, el paquete P4 cubre la cadena completa de «ver el sistema respirar»:

- **Leer** las cargas de dispositivo sin privilegios (contadores PDH de Windows), en el hilo del colector.
- **Recordar** la última hora en memoria por dispositivo y dibujar el minuto (o la hora) como curvas suaves.
- **Mover** esas curvas de forma continua entre muestras de 1 s, con modos de ahorro de frames.
- **Describir** la máquina una sola vez (CPU, memoria, GPU, red, discos y su salud) para los subtítulos y detalles.
- **Medir** lo que Windows no da sin driver (temperaturas de GPU/disco, batería) y el tráfico de red por proceso (ETW, solo elevado).

Regla de fondo del proyecto que este paquete cumple: nada de esto corre en el hilo de la ventana;
todo se lee en el colector (1 s, hilo propio) o en `crate::blocking::run`, y la ventana solo dibuja
`Snapshot` (`AGENTS.md:48`, `src/collector.rs:1-3`).

## 2) Componentes

| Archivo | Líneas | Rol |
| --- | --- | --- |
| `src/perf.rs` | 1-530 | Página Performance: paneles, detalle en vivo y de hardware, gráfico grande con tooltip, panel expandido (hora diezmada) |
| `src/chart/mod.rs` | 1-6 | Declara el módulo de gráficos propios (sin ejes ni hit-testing de `AreaChart`) |
| `src/chart/flow.rs` | 1-262 | Reloj de flujo de las curvas y modos `Smooth/Balanced/PowerSaving/Off` |
| `src/chart/monotone.rs` | 1-99 | Interpolación cúbica monótona (Fritsch–Butland) que nunca sobrepasa los datos |
| `src/chart/sparkline.rs` | 1-251 | Curva+relleno de paneles/tarjetas y columnas por muestra para celdas de tabla; caché de la curva construida |
| `src/motion/mod.rs` | 1-30 | Núcleo de movimiento como funciones puras de un reloj (hoy sin uso fuera de tests: ver §5) |
| `src/motion/clock.rs` | 1-87 | Reloj con tope de avance por tick (`MAX_DT` = 50 ms) |
| `src/motion/ease.rs` | 1-74 | Curvas de easing (`smoothstep`, `ease_out_cubic`, `ease_out_quint`) y `progress` |
| `src/motion/fade.rs` | 1-91 | Fundido con easing quíntico y reversión sin saltos |
| `src/motion/spring.rs` | 1-240 | Muelles amortiguados en forma cerrada (crítico/sub/sobreamortiguado) y `Motion` con velocidad |
| `src/sensors.rs` | 1-190 | Página Sensores: bucle de lectura en hilo propio (3 s, solo visible), timeout de 8 s, lista de «necesita driver» |
| `src/win/pdh.rs` | 1-438 | Cargas de dispositivo desde contadores PDH (`DeviceLoad`: cores, discos, NICs, GPU, memoria GPU, MHz) |
| `src/win/hwinfo.rs` | 1-1048 | Descripción de hardware de una vez: CPU/cachés/clase de núcleo, SMBIOS, DXGI, red, discos y salud NVMe/SMART |
| `src/win/sensors.rs` | 1-222 | Sensores sin driver: temperatura/ventilador GPU vía `D3DKMTQueryAdapterInfo`, temperaturas de disco, batería por IOCTL |
| `src/win/netetw.rs` | 1-216 | Tráfico de red por proceso vía sesión ETW en tiempo real (provider Kernel-Network) |
| Apoyo: `src/history.rs` | 1-350 aprox. | Hora retenida por dispositivo, escalas «nice» 1/2/5×10ⁿ, `Reading` (valor + serie del minuto) |
| Apoyo: `src/collector.rs` | 1-154, 183-262, 274-402 | Hilo `hypertask-collector`, ritmo 1 s/5 s/dormido, ensamblado del `Snapshot` |
| Apoyo: `src/win/sysproc.rs` | 179-209 | `GetSystemTimes`, `GlobalMemoryStatusEx`, `GetPerformanceInfo` (CPU total y RAM) |

## 3) Fuentes de datos por dispositivo

El colector corre en su hilo propio `hypertask-collector`
(`src/collector.rs:114-152`). Ritmo: **1 s** con ventana visible, **5 s** oculta pero con
necesidad en segundo plano, y nada (solo sondeo de despertar cada 1 s) dormida
(`src/collector.rs:19-27`, `src/collector.rs:48-63`). Al volver de dormir descarta la primera
pasada («prime») para no promediar el sueño entero (`src/collector.rs:71-75`,
`src/collector.rs:98-99`).

| Dispositivo | API / contador | Hilo | Frecuencia | Primera muestra | Errores |
| --- | --- | --- | --- | --- | --- |
| **CPU total %** (panel) | `GetSystemTimes` (idle/kernel/user) vía `src/win/sysproc.rs:179-183`; el colector resta la pasada anterior (`kernel+user` incluye idle) (`src/collector.rs:256`, `src/collector.rs:274-280`) | Colector | 1 pasada por ciclo (1 s visible) | Sin pasada previa: `prev_system = None` ⇒ `(0,0)` y `share()` devuelve `0.0` (`src/collector.rs:274-288`, `src/collector.rs:394`). El código empuja ese 0 a la historia; **no verificado** en vivo si se ve como 0 un instante o queda tapado por el estado skeleton | `system_times()` devuelve `None` ⇒ ese ciclo la resta no tiene base y CPU total = 0 |
| **CPU por núcleo** | PDH `\Processor Information(*)\% Processor Time` (`src/win/pdh.rs:131`); parseo `grupo, índice`, `_Total` excluido (`src/win/pdh.rs:267-286`) | Colector (la query PDH vive solo ahí: `unsafe impl Send` con ese comentario, `src/win/pdh.rs:99-100`) | 1 por pasada | Vacía hasta tener dos muestras; la doc del módulo promete «—» y no ceros inventados (`src/win/pdh.rs:4-5`) — ver matiz abajo | Contador inexistente ⇒ `None` solo para ese valor (`src/win/pdh.rs:110-120`). Tope defensivo de 1024 núcleos (`src/win/pdh.rs:282`) |
| **CPU MHz** (detalle y Sensores) | `\Processor Information(_Total)\Processor Frequency` × `\% Processor Performance` (con `NOCAP100`, puede pasar de 100) (`src/win/pdh.rs:129-130`, `src/win/pdh.rs:143-144`, `src/win/pdh.rs:159`) | Colector | 1 por pasada | `None` mientras falte alguna de las dos muestras (`zip`) | Mismo mecanismo PDH; el detalle muestra `—` (`src/perf.rs:175`) |
| **RAM %** (panel) | `GlobalMemoryStatusEx` (total/disponible) vía `src/win/sysproc.rs:186-193`; % = usado/total calculado en historia (`src/history.rs:125-127`) | Colector | 1 por pasada; **instantáneo, no necesita dos muestras** | Disponible desde la primera pasada con `mem_total > 0`; si es 0 no empuja punto (`src/history.rs:125-127`) | `memory()` falla ⇒ `unwrap_or_default()` = (0,0) (`src/collector.rs:257`): sin punto nuevo |
| **RAM detalle** (committed/cached) | `GetPerformanceInfo` (`CommitTotal`, `CommitLimit`, `SystemCache` × tamaño de página) (`src/win/sysproc.rs:196-204`) | Colector | 1 por pasada | `Option` en el snapshot; detalle con `—` si falta (`src/perf.rs:184-188`) | `None` ⇒ detalle «—» |
| **Disco físico** (activo %, leer/escribir B/s, respuesta ms) | PDH `\PhysicalDisk(*)\% Idle Time` (activo = 100 − idle), `Disk Read/Write Bytes/sec`, `Avg. Disk sec/Transfer` (`src/win/pdh.rs:122-125`, `src/win/pdh.rs:150-155`, `src/win/pdh.rs:239-265`) | Colector | 1 por pasada | El disco **solo se lista si tiene contador de idle** (`src/win/pdh.rs:238`, `src/win/pdh.rs:248-262`); las tasas son 0 hasta la segunda muestra (test `a_second_sample_gives_values`, `src/win/pdh.rs:426-437`). Instancia parseada como `número + letras` (`"1 C: E:"`, `_Total` no es disco) (`src/win/pdh.rs:230-236`) | Sin idle ⇒ el disco no aparece en `disks` y su panel queda sin datos (`src/perf.rs:190-198` devuelve lista vacía). Respuesta: segundos ×1000 (`src/win/pdh.rs:259`) |
| **Red total** (rx+tx, bits/s) | PDH `\Network Interface(*)\Bytes Received/sec` + `Bytes Sent/sec`, sumados por el código (no se usa `_Total`) (`src/win/pdh.rs:126-127`, `src/win/pdh.rs:156-157`, `src/win/pdh.rs:288-292`); la historia multiplica por 8 (bits) (`src/history.rs:134-136`) | Colector | 1 por pasada | `net_rx_bps/net_tx_bps: Option` (`src/win/pdh.rs:72-73`); detalle con `—` si `None` (`src/perf.rs:200-201`) | Adaptador sin contador tx ⇒ tx = 0 y sí se lista (necesita rx) (`src/win/pdh.rs:288-302`). Tope 256 NICs |
| **Red por proceso** | ETW: sesión en tiempo real sobre `Microsoft-Windows-Kernel-Network`, eventos TCP/UDP v4/v6 con PID+bytes (ver §7) | Hilo propio `hypertask-network` para entregar eventos (`src/win/netetw.rs:141-165`); el colector drena totales una vez por pasada (`src/win/netetw.rs:85-87`, `src/collector.rs:261`) | Eventos continuos; lectura 1/s | Solo si elevado: sin elevar, `net = false` y la columna lo dice en vez de mostrar ceros (`src/win/netetw.rs:1-4`, `src/collector.rs:193-196`) | `StartTrace`/`EnableTraceEx2` fallan ⇒ `Err` con mensaje, el colector loguea `warn` y desactiva (§7) |
| **GPU %** (motor más ocupado) | PDH `\GPU Engine(*)\Utilization Percentage`: suma por motor (todo lo desde `luid_…` en el nombre de instancia) entre procesos y se toma el motor máximo, clamp 0..100 (`src/win/pdh.rs:128`, `src/win/pdh.rs:158`, `src/win/pdh.rs:219-228`) | Colector | 1 por pasada | `Option<f32>`; sin contadores GPU (VMs) el panel muestra «—» (`src/history.rs:74-78`, `src/perf.rs:369-378`) | Contador inexistente ⇒ `gpu = None` solo ese valor (`src/win/pdh.rs:110`). Por proceso: motor más ocupado del PID, solo si > 0 (`src/win/pdh.rs:319-332`) |
| **GPU memoria** (detalle) | PDH `\GPU Adapter Memory(*)\Dedicated/Shared Usage`, emparejados por nombre de adaptador LUID (`src/win/pdh.rs:132-133`, `src/win/pdh.rs:149`, `src/win/pdh.rs:304-317`) | Colector | 1 por pasada | Vacía hasta tener muestras; adaptador necesita contador dedicado para listarse. Tope 64 | Sin dedicado ⇒ no se lista; sin compartida ⇒ 0 (`src/win/pdh.rs:306-313`) |

**Sobre la primera muestra («—») hay una tensión entre doc y código que conviene dejar registrada:**
la doc de `pdh.rs` dice que todo valor es `None` hasta poder calcularse y que la interfaz muestra
«—» en vez de un cero inventado (`src/win/pdh.rs:4-5`), y `history.rs` repite que el valor es `—`
mientras no haya datos (`src/history.rs:74-78`, `src/history.rs:188-189`). Pero los contadores
*wildcard* devuelven `Some(vec)` filtrando instancias con `CStatus != 0`
(`src/win/pdh.rs:191-217`): en la primera pasada eso puede dar una lista vacía válida, que
`sample()` suma como 0 (`src/win/pdh.rs:156-160`) y la historia empuja como punto 0 (red
`src/history.rs:134-136`, GPU `src/history.rs:137-139`). El propio test de PDH asume tasas en 0 en
la primera muestra (`src/win/pdh.rs:429`). Es decir: **«—» garantizado cuando el contador no
existe o PDH no abre; primera pasada con ceros en tasas wildcard según la lectura del código —
no verificado en vivo** (este estudio no ejecutó nada). Sí es «—» seguro antes del primer
snapshot (estado skeleton/vacío del panel, `src/perf.rs:369-378`) y cuando una `Option` es `None`.

**Errores PDH en general:** si `PdhOpenQueryW` falla, `Counters::open()` devuelve `None` con
`warn` («performance counters are unavailable») y el colector usa `DeviceLoad::default()` para
siempre (`src/win/pdh.rs:103-109`, `src/collector.rs:192`, `src/collector.rs:258`). Si
`PdhCollectQueryData` falla en una pasada, esa pasada entera devuelve default vacío
(`src/win/pdh.rs:139-141`). Cada contador se agrega aislado: el que no existe en esa máquina deja
solo su valor en `None`, con `info` de diagnóstico (`src/win/pdh.rs:110-120`). La query se cierra
al dropear `Counters` (`src/win/pdh.rs:165-171`).

## 4) Paneles y detalle

**Grilla y apertura.** Dos columnas; el panel GPU, si quedaría solo en su fila, ocupa todo el
ancho, y un panel abierto ocupa todo el ancho (`w = 1.0` vs `0.5`)
(`src/perf.rs:433-446`). Altura del gráfico: 120 px cerrado, 200 px abierto (`src/perf.rs:366`,
`src/perf.rs:371`). El detalle (líneas de texto en vivo + de hardware, con wrap) **solo se dibuja
expandido y si no está vacío** (`src/perf.rs:410-420`). Subtítulo con el nombre propio del
dispositivo (CPU por nombre del registro, RAM por capacidad instalada, disco por modelo, red por
nombre de conexión, GPU por nombres DXGI unidos con coma) (`src/perf.rs:86-94`). Sin datos, el
valor va atenuado (`text_tertiary`) en vez del color del dispositivo (`src/perf.rs:358-363`).

**Detalle en vivo vs de hardware.** `details()` compone por dispositivo: CPU (procesos, hilos,
MHz actual, uptime), memoria (en uso, disponible, comprometida, cached), disco (tiempo activo,
lectura, escritura, respuesta), red (recibido/enviado en bits/s ×8), GPU (sin líneas en vivo,
solo hardware) (`src/perf.rs:168-205`). `hardware_details()` agrega lo estático de §6
(`src/perf.rs:97-166`). Ambos se concatenan al armar el panel (`src/perf.rs:234-238`).

**Escalas.** Solo la red usa escala variable: `nice_ceiling` elige el menor **1, 2 o 5 × 10ⁿ** ≥ al
pico, con piso de 1 Mbit/s para que una red idle no magnifique ruido (`src/history.rs:17-18`,
`src/history.rs:60-72`, `src/history.rs:181`). CPU, memoria, disco (tiempo activo %) y GPU tienen
tope fijo 100 (`src/history.rs:172-180`). El pico se calcula sobre lo que se dibuja: últimos 60
puntos para el minuto, máximo de la hora para el panel abierto, así un spike viejo no aplasta el
minuto (`src/history.rs:53-57`, `src/history.rs:163-164`, `src/history.rs:185-200`). El techo de
escala se escribe entero en la esquina del gráfico (`100%`, `5 MB/s`, `10 Mbps`) quitando la
fracción `,0`/`.0` (`src/perf.rs:284-287`, `src/perf.rs:341-349`), porque en tasas la escala
cambia y hay que decir qué significa el tope (`src/perf.rs:289-291`).

**Ventana de 60 s vs hora retenida.** La historia guarda **3600 segundos por dispositivo**
(`60 * 60` `f32`, «ya es nada») en memoria del lado UI, un punto por pasada del colector
(`src/history.rs:1-2`, `src/history.rs:13-15`, `src/history.rs:26-31`). Los paneles cerrados y las
tarjetas dibujan los últimos 60 (`POINTS = 60`, `src/history.rs:12-13`,
`src/history.rs:186-192`). Al abrir un panel se construye su hora **una vez por muestra y solo
para ese panel** (`Hour::of`, `src/perf.rs:44-67`): la serie completa se guarda aparte para el
tooltip y la dibujada se diezma a lo ancho del gráfico. El diezmado conserva ambos extremos y el
pico de cada bucket (un spike de 1 s sigue visible), cuenta buckets desde el punto más nuevo para
que la línea no tiemble al fluir, y no diezma el tooltip (`src/perf.rs:257-280`). Ancho tope de
dibuja: `PANEL_WIDTH_PX = 1400` (`src/perf.rs:257-259`). Dato de apoyo: además de la hora
principal se retienen desde ya (aunque aún no se dibujan) cores, NICs separadas y memoria GPU
dedicada/compartida (`src/history.rs:98-111`, `src/history.rs:140-159`).

**Tooltip y relleno.** Los puntos cortos se rellenan a la izquierda con `None` (el punto más
nuevo siempre al borde derecho) (`src/perf.rs:244-255`). Sobre la curva propia va un
`AreaChart` invisible con los puntos en las mismas x, solo para el hover; su etiqueta x nombra
«hace N segundos» y `None` se muestra como «—» (`src/perf.rs:304-320`). La curva visible es la
propia monótona porque la única curva suave de `AreaChart` (natural) se pasa bajo 0 y sobre 100
(`src/perf.rs:282-283`). El gráfico lleva grilla tenue en cuartos (`src/perf.rs:321-330`).

## 5) Motion

**Dos relojes distintos, no confundirlos:**

1. **El flujo de las curvas** (`src/chart/flow.rs`): la posición es función del instante, no de
   cuántos frames se dibujaron (`src/chart/flow.rs:1-6`). Cada muestra llega con `arrive()`; la
   línea se desplaza 1 paso por segundo (`INTERVAL` del colector) y el punto nuevo entra por la
   derecha justo cuando vence el siguiente, mostrando el valor del segundo anterior — ese segundo
   de retardo es lo que permite moverse sin adivinar (`src/chart/flow.rs:2-4`,
   `src/chart/flow.rs:70-84`). Una muestra temprana no hace saltar la línea (arrastra el resto,
   nunca más de un paso atrás); una tardía arranca desde paso completo
   (`src/chart/flow.rs:67-73`); un colector parado deja la línea en su fin (`clamp 0..=1`)
   (`src/chart/flow.rs:75-84`); pausada se congela exacta y al reanudar fluye desde paso completo
   (`src/chart/flow.rs:86-99`).
2. **El núcleo `src/motion/**`** (reloj con tope de 50 ms por tick, springs en forma cerrada,
   easings, fade): funciones puras de un reloj para que una animación dure lo mismo a 60, 144 o
   240 fps (`src/motion/mod.rs:1-7`, `src/motion/clock.rs:1-8`, `src/motion/spring.rs:1-3`). Con
   `animate = false` todo devuelve el estado final al instante (`src/motion/mod.rs:5-6`,
   `src/motion/ease.rs:6-11`, `src/motion/fade.rs:30-37`, `src/motion/spring.rs:78-83`).
   **Hoy está sin conectar**: el propio módulo dice que fuera de los tests nada dibuja con esto y
   que el flujo de gráficos tiene su propio reloj (`#![allow(dead_code)]`)
   (`src/motion/mod.rs:8-10`). Los springs de la casa (SNAPPY/SMOOTH/LIVELY/BOUNCY) quedan
   definidos para cuando aterrice (`src/motion/mod.rs:17-30`).

**Cómo se construyen las curvas por muestra.** Al cambiar la serie (`Arc<Series>` nuevo) o el
tamaño, `build()` convierte los valores a puntos (x por `point_x`, y = fondo − alto×share,
clamp 0..1, no-finito ⇒ 0) y los pasa por la monótona una sola vez; eso se cachea en `Built`
(puntos + segmentos Bézier + `step`) (`src/chart/sparkline.rs:49-61`,
`src/chart/sparkline.rs:126-144`, `src/chart/sparkline.rs:184-214`). La monótona de
Fritsch–Butland pone tangente nula en picos/valles y media armónica ponderada en el resto, para
que ningún punto de control salga del rango de su segmento (`src/chart/monotone.rs:1-2`,
`src/chart/monotone.rs:21-34`). En celdas de tabla no se usa curva: columnas-quads, porque el
renderer re-rasteriza cada path por frame y una tabla muestra 30+ gráficos
(`src/chart/sparkline.rs:103-124`).

> **Discrepancia doc/código (relevante para §5 del encargo):** el encabezado de `sparkline.rs`
> dice que la curva «se convierte en triángulos cuando llega una muestra y se conserva; un frame
> solo mueve los triángulos de lado» (`src/chart/sparkline.rs:1-4`), y el README repite «built
> into triangles once per sample» (`README.md:225-226`). El código actual **no** guarda
> triángulos: guarda puntos y segmentos Bézier, y **reconstruye el `Path` en cada frame** con
> `PathBuilder` a la posición del frame — el propio comentario de `Built` lo admite («rf-gpui's
> paths can't be moved once built… the paths are built again each frame from these»)
> (`src/chart/sparkline.rs:55-57`, `src/chart/sparkline.rs:63-85`, `src/chart/sparkline.rs:152-174`).
> Lo que sí se ahorra por frame es la interpolación y el layout (solo se rehace el path ya
> resuelto). **No verificado** en ejecución; es lectura directa del código.

**Modos.** `ChartMode` (`src/chart/flow.rs:16-25`): `Smooth` = cada frame de la pantalla
(`Frame::Next`); `Balanced` = frame cada 16 667 µs (≈60/s) aunque la pantalla dé más;
`PowerSaving` = solo cuando la línea cruza un píxel entero (redondeo a píxel, espera mínima de
4 ms para no girar la ventana); `Off` = un redibujo por muestra, sin flujo
(`src/chart/flow.rs:39-43`, `src/chart/flow.rs:103-124`). Nombres aceptados: `smooth`,
`balanced`, `power|powersaving|power-saving|power_saving`, `off` (`src/chart/flow.rs:27-37`).
Arranque: variable `HYPERTASK_CHART_MODE`, por defecto `Balanced`; Animations off fuerza `Off`
(esto último según README `README.md:230-233`; en `app.rs` se lee la variable,
`src/app.rs:495-498` — **no verificado** el forzado en el alcance de P4).
El gráfico reporta su `step` (px por paso) a un `widest_step` compartido y `PowerSaving` temporiza
con el mayor (`src/chart/sparkline.rs:143-149`, `src/chart/flow.rs:127-137`).

**Costo de frames — qué respalda el código y qué no.** El código respalda los *modos* y sus
intervalos, no los porcentajes de CPU. Las cifras del README son mediciones declaradas (build
release, 16 núcleos lógicos, ventana no al frente): Off 1,6 %, Power 1,9 %, Balanced 8,9 %,
Smooth 33 % (`README.md:237-240`), y una segunda tanda más nueva y honesta: Balanced 10,3 %,
Off 2,0 % con strip visible; sin strip 2,0 % en todo modo; Balanced **supera el presupuesto del
6 %** para cinco gráficos fluyendo (`README.md:242-250`). El README atribuye el costo a que el
renderer re-rasteriza los dos paths de cada gráfico por frame (`README.md:247-249`) — coherente
con el `path()` por frame observado arriba, e **incoherente** con la frase de «triángulos
conservados» del mismo README (`README.md:225-226`). Conclusión P4: tratar los % como
**históricos/no re-medidos en este estudio**; el mecanismo real es «camino Bézier reconstruido y
re-rasterizado por frame, interpolación cacheada por muestra».

## 6) HWInfo: lo que se lee una sola vez en background

`Hardware::read()` se lanza **una vez**, en un hilo `blocking` llamado `hypertask-hardware`, y el
resultado queda en un campo `Arc` para toda la vida de la ventana (`src/app.rs:341-366`). El
módulo lo justifica: no cambia mientras la máquina corre y se lee sin administrador
(`src/win/hwinfo.rs:1-3`). Matiz: los **discos** se vuelven a enumerar en cada ciclo de Sensores
porque `win::sensors::read()` llama a `hwinfo::disks()` por pasada (`src/win/sensors.rs:65-75`) —
temperatura de disco puede refrescarse; el objeto `Hardware` de la página Performance no.

| Bloque | Qué se lee | API / origen |
| --- | --- | --- |
| CPU nombre/base | `ProcessorNameString` y `~MHz` de `HKLM\HARDWARE\DESCRIPTION\System\CentralProcessor\0` | Registro (`src/win/hwinfo.rs:147-156`) |
| CPU sockets/cores/cachés/núcleos lógicos | `GetLogicalProcessorInformationEx(RelationAll)`: cuenta `RelationProcessorCore`/`RelationProcessorPackage` y suma cachés L1/L2/L3 por nivel (con chequeo de límites registro a registro); lógicos por `GetActiveProcessorCount(ALL_PROCESSOR_GROUPS)` | (`src/win/hwinfo.rs:152-189`) |
| CPU virtualización | `IsProcessorFeaturePresent(PF_VIRT_FIRMWARE_ENABLED)` | (`src/win/hwinfo.rs:153`) |
| CPU clase por núcleo (P/E/LP) | `GetSystemCpuSetInformation` → `EfficiencyClass` por (grupo, índice); `classify()` nombra por rango: una sola clase ⇒ todo Performance; dos ⇒ la menor Efficiency; ≥3 ⇒ menor LowPower (`src/win/hwinfo.rs:191-256`) |
| Memoria instalada | `GetPhysicallyInstalledSystemMemory` (lo que los módulos suman, no lo usable) | (`src/win/hwinfo.rs:258-260`) |
| Memoria slots/velocidad/form factor | Tabla firmware SMBIOS (`GetSystemFirmwareTable(RSMB)`), tipos 16 (slots totales si `Use=3`) y 17 (ocupado si tamaño ∉ {0, 0xFFFF}; velocidad configurada @0x20 o nominal @0x15, se toma la menor; form factor 0x09 DIMM / 0x0D SODIMM / 0x0B Row of chips). Todo con chequeo de límites: «una tabla de firmware es lo que el fabricante escribió» | (`src/win/hwinfo.rs:261-339`) |
| GPU nombre/memoria/driver | `CreateDXGIFactory1` + `EnumAdapters1`/`GetDesc1`; saltea adaptadores software (`DXGI_ADAPTER_FLAG_SOFTWARE`); **deduplica por nombre** (una tarjeta se lista una vez por salida que maneja); versión de driver de usuario desde `CheckInterfaceSupport(IDXGIDevice)` empaquetada en 4×16 bits; dedicada/compartida del descriptor | (`src/win/hwinfo.rs:341-375`) |
| Red principal | `GetAdaptersAddresses` con gateways incluidos; solo adaptador **up y con gateway**; prefiere físico (Ethernet=6 / Wi-Fi=71) sobre túnel/VPN; velocidad de enlace salvo 0/`MAX`; IPv6 no-enlace-local desplaza a link-local | (`src/win/hwinfo.rs:377-430`) |
| Discos lista | Letras: `GetLogicalDrives` + tipo fijo/removible + `IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS`. Físicos: `\\.\PhysicalDrive0..63`, corta tras >8 números vacíos seguidos. Modelo/bus/removible: `STORAGE_DEVICE_DESCRIPTOR` vía `IOCTL_STORAGE_QUERY_PROPERTY` (vendor+producto); SSD/HDD: propiedad 7 (seek penalty 0=SSD); tamaño: `IOCTL_DISK_GET_DRIVE_GEOMETRY_EX`. Kind final: `SSD (NVMe)` (bus 17), `SSD (USB)` (bus 7), `Removable` | (`src/win/hwinfo.rs:802-862`, `src/win/hwinfo.rs:516-538`) |

**Salud de discos (NVMe/SMART, miniport stornvme).** Es la parte más delicada y va con guarda de
controlador, todo sin administrador:

- El servicio del controlador se resuelve por la cadena SetupDi/CfgMgr32: interfaz de disco →
  `IOCTL_STORAGE_GET_DEVICE_NUMBER` (matchea número) → instancia DevInst → padre PnP
  (`CM_Get_Parent`) → `DEVPKEY_Device_Service` (`CM_Get_DevNode_PropertyW`)
  (`src/win/hwinfo.rs:727-778`).
- **NVMe (bus 17): solo si el servicio es `stornvme`** (miniport inbox de Microsoft, «el único
  driver conocido que responde consultas de protocolo de forma segura; algunos miniports de
  vendor se cuelgan o crashean la máquina»), se pide la log page 02h vía
  `STORAGE_PROTOCOL_SPECIFIC_DATA` + `IOCTL_STORAGE_QUERY_PROPERTY` y se parsea: byte0
  critical-warning (falla si bits 0, 2 o 3 — spare bajo umbral, confiabilidad degradada, solo
  lectura; el bit 1 de temperatura es solo aviso), bytes1-2 temperatura compuesta en Kelvin
  (válida ≥250, −273), byte3 spare %, byte5 % de endurance usado (255 = saturación real, no
  «sin dato») (`src/win/hwinfo.rs:589-653`, `src/win/hwinfo.rs:780-800`).
- **SATA: solo tras `storahci`/`atapi`**, se usa la consulta legacy
  `IOCTL_STORAGE_PREDICT_FAILURE` (predicción + sector SMART de 512 B): atributo C2h =
  temperatura (primer byte raw, válida 1..99), 05h = sectores reasignados (raw 6 bytes); exige al
  menos un atributo presente o devuelve nada. Se abre solo-lectura primero y solo si hace falta
  lectura+escritura elevado (`src/win/hwinfo.rs:540-587`, `src/win/hwinfo.rs:788-800`).
- **Todo lo demás (USB bridges, RAID/RST, discos virtuales, controlador no nombrable): sin
  lectura de salud** — no aplicar el layout ATA a bytes de vendor (`src/win/hwinfo.rs:780-787`).
- En la UI, spare y reasignados en 0 se **ocultan** (un spare 0 en disco sano es controlador que
  no lo reporta; el agotamiento real levanta el bit de warning NVMe), y el resto de campos `None`
  simplemente no se muestran (`src/perf.rs:149-161`, `src/win/hwinfo.rs:54-56`).

## 7) Sensores y ETW de red por proceso

**Sensores sin driver** (`src/win/sensors.rs`, `src/sensors.rs`):

- Qué se lee: GPU temperatura/ventilador por adaptador (vía DXGI + thunk kernel
  `D3DKMTQueryAdapterInfo` tipo `KMTQAITYPE_ADAPTERPERFDATA`; temperatura en décimas de grado,
  0 o absurda = no reportada; adaptador software salteado y deduplicado por nombre), temperaturas
  de disco (las de `hwinfo::disks()`), y batería: `GetSystemPowerStatus` + IOCTLs de la clase
  batería (tag, información — capacidades/diseño/carga completa/ciclos —, estado — potencia en mW
  con signo, voltaje); desgaste = 100 − carga/diseño (`src/win/sensors.rs:60-123`,
  `src/win/sensors.rs:142-192`). Lo que solo da un driver (temp de CPU, ventiladores, voltajes) se
  **lista como «necesita driver» sin adivinar**; HyperTask nunca instala un driver de kernel
  (`src/win/sensors.rs:1-5`, `src/sensors.rs:177-181`). El reloj de CPU en la página viene del
  colector, no de un sensor (`src/sensors.rs:91-97`).
- Cuándo/cómo: bucle propio que solo lee si la página está mostrada (`shown`), cada **3 s**, con
  wake inmediato al abrir; la lectura va por `blocking::run("hypertask-sensors", …)`, o sea hilo
  aparte (`src/sensors.rs:20-23`, `src/sensors.rs:37-84`). **Timeout de 8 s con matiz:** al
  vencer, no abandona la lectura colgada (una segunda se sumaría a la colgada) sino que sigue
  esperando *esa* respuesta; mientras tanto quedan las últimas lecturas en pantalla
  (`src/sensors.rs:44-59`). Es decir, el «timeout» acota el abandono conceptual, no un corte duro
  del hilo: si el driver se cuelga para siempre, la página deja de refrescar pero no se congela.
- Sin administrador: todo lo anterior está pensado para funcionar elevado o no; el test lo afirma
  (`src/win/sensors.rs:215-221`).

**ETW de red por proceso** (`src/win/netetw.rs`):

- **Sesión y permisos.** Nombre fijo `rustyfiles-hypertask-network`
  (`src/win/netetw.rs:21`). `start()` primero **detiene cualquier sesión con ese nombre**
  (residuo de un crash), luego `StartTraceW` en modo tiempo real (`FlushTimer = 1`, entrega al
  menos 1/s), y habilita el provider `Microsoft-Windows-Kernel-Network`
  (`0x7dd42a49…`) a nivel Information con keywords IPv4|IPv6 (`0x30`)
  (`src/win/netetw.rs:90-140`). Arrancar una sesión ETW así **necesita administrador**: el
  colector solo lo intenta si `is_elevated()` y, si falla, loguea `warn` y deja el indicador en
  falso — la columna de red por proceso lo dice en vez de mostrar ceros
  (`src/win/netetw.rs:1-7`, `src/collector.rs:169-170`, `src/collector.rs:192-196`).
- **Eventos.** Hilo `hypertask-network` con `OpenTraceW` + `ProcessTrace` (bloqueante hasta que
  la sesión se detiene) y callback `on_event` que acumula en un `Mutex<HashMap<PID,(tx,rx)>>`
  global (`src/win/netetw.rs:141-167`, `src/win/netetw.rs:68-82`). Se aceptan TCP/UDP v4/v6
  envío (10/26/42/58) y recepción (11/27/43/59); PID y tamaño salen de los primeros 8 bytes del
  payload; se **excluye tráfico local** (loopback o misma IP origen/destino) para que la suma por
  procesos no supere el total de los adaptadores (`src/win/netetw.rs:29-66`). Fallo de
  `EnableTraceEx2` ⇒ detiene la sesión recién creada y devuelve `Err`
  (`src/win/netetw.rs:137-140`).
- **Lectura:** `take()` drena el mapa; el colector lo llama una vez por pasada solo si la sesión
  arrancó, y convierte bytes acumulados a B/s dividiendo por los segundos reales entre pasadas
  (`src/win/netetw.rs:84-87`, `src/collector.rs:261`, `src/collector.rs:357-360`).
- **Limpieza al cerrar:** el cierre de ventana llama `netetw::stop()` (con comentario: «una
  sesión de trace sobrevive a su proceso si no se la detiene») (`src/main.rs:84-88`); `stop()` es
  `ControlTraceW(STOP)` por nombre fijo (`src/win/netetw.rs:103-114`). Al detenerse,
  `ProcessTrace` retorna, se hace `CloseTrace` y el hilo termina (`src/win/netetw.rs:156-163`).
  No se guarda `JoinHandle`: el hilo queda desacoplado y muere solo cuando la sesión para.
- **Limpieza tras crash:** una sesión viva queda huérfana en Windows (no muere con el proceso
  porque es del kernel), pero el nombre fijo hace que la **próxima** ejecución la detenga antes
  de crear la suya (`src/win/netetw.rs:6-7`, `src/win/netetw.rs:116-118`). Lo mismo cubre el
  restart interno del colector tras un panic: `Collector::new` vuelve a llamar `start()`, que
  detiene la sesión anterior antes de crear la nueva (`src/collector.rs:144-147`,
  `src/collector.rs:192-196`). **Borde:** dos instancias concurrentes compartirían nombre — la
  segunda detendría la sesión de la primera («quien la haya empezado», `src/win/netetw.rs:103`);
  la instancia única es tema de P1 y acá queda **no verificado**. Otro borde: si `OpenTraceW`
  falla dentro del hilo, `start()` ya devolvió `Ok` y el colector cree que hay red por proceso,
  pero nunca llegarán eventos (ceros eternos) (`src/win/netetw.rs:141-155` vs
  `src/collector.rs:193-196`) — solo un `warn` en log lo delata.

## 8) Casos borde y no verificado

**Casos borde cubiertos por el código (lectura):**

- **VMs / máquinas sin contadores GPU o sin PDH:** la query o el contador faltante degradan solo
  ese valor a «—»; PDH caído del todo ⇒ todo el bloque de dispositivos en «—», el resto del
  snapshot (CPU total, RAM) sigue funcionando (`src/win/pdh.rs:103-120`,
  `src/collector.rs:192`, `src/collector.rs:258`).
- **Primera pasada:** tasas sin base de dos muestras (ver §3 el matiz cero-vs-«—»); historial
  corto se dibuja creciendo desde la derecha, rellenado a la izquierda con `None`
  (`src/perf.rs:247-255`, `src/chart/sparkline.rs:88-90`).
- **Colector con panic:** el hilo lo atrapa (`catch_unwind`), recrea el estado entero (incluidos
  `Counters` PDH y la sesión ETW, que `start()` detiene y recrea) y sigue; la app no se entera
  (`src/collector.rs:136-148`).
- **Snapshot que la UI no llega a consumir:** el canal es de capacidad 1 y lo lleno se descarta
  con `debug`, nunca se encola rancio (`src/collector.rs:111-141`).
- **Dormido/desperte:** sin ventana ni necesidad, cero pasadas; a la vuelta se hace una pasada
  «prime» descartada para que las tasas no promedien todo el sueño (`src/collector.rs:21-27`,
  `src/collector.rs:71-75`, `src/collector.rs:98-99`).
- **Disco que aparece/desaparece entre pasadas:** su historia se retiene/filtra por número
  (disco retirado ⇒ historia descartada); adaptador de red igual por nombre
  (`src/history.rs:132-133`, `src/history.rs:154-155`). Sin punto en una pasada simplemente no
  empuja (red sin `Option` completa, GPU sin valor, RAM con total 0) — huecos, no ceros, en
  esas series (`src/history.rs:125-159`).
- **Valores absurdos:** shares clamp 0..1 y no-finitos a 0 en el dibujo (`src/chart/sparkline.rs:203-211`);
  `build()` devuelve `None` con <2 puntos, max ≤0/no-finito o lienzo degenerado y el panel cae a
  skeleton/blanco/`no_data` según estado (`src/chart/sparkline.rs:189-195`, `src/perf.rs:369-378`).
  Aritmética de red con `saturating_*` al pasar a bits (`src/history.rs:135`, `src/history.rs:151-152`).
- **SMART/NVMe hostiles:** puerta por servicio de controlador (§6); sector todo-ceros no cuenta
  como reporte; temperaturas fuera de rango (SMART 1..99 °C, NVMe <250 K) se descartan
  (`src/win/hwinfo.rs:551-556`, `src/win/hwinfo.rs:582-585`, `src/win/hwinfo.rs:600-607`).
- **GPU multi-adaptador:** vídeo duplicado se deduplica por nombre en DXGI y en sensores; la
  cifra de uso es el motor más cargado sumando procesos (`src/win/hwinfo.rs:359-372`,
  `src/win/pdh.rs:219-228`).

**No verificado (sin ejecución; este estudio es solo lectura):**

- Que los contadores PDH existan y rindan en esta PC, y el comportamiento real de la primera
  pasada (¿ceros de un segundo o «—»?) — la lectura sugiere ceros en tasas wildcard, contra lo
  que promete la doc del módulo (§3).
- La frase de «triángulos por muestra» del README/encabezado de `sparkline.rs` frente al
  `PathBuilder` por frame del código (§5): discrepancia de lectura, sin medición nueva.
- Los % de CPU por modo del README (históricos, otra build/otra pantalla) y si `Balanced` sigue
  sobre el presupuesto del 6 %: **no re-medido**.
- Escritura del forzado `Off` por Animations de rustyfiles y el dónde exacto se construye
  `Hour::of` por muestra (asumido por el contrato de `PerfState`, `src/perf.rs:44-50`; el
  consumidor vive en `app.rs`, fuera del alcance estricto de P4).
- ETW en vivo: permisos reales sin elevar (`Err` esperado, testeado solo como aserción,
  `src/win/netetw.rs:209-215`), eventos v6 con su layout de 16 bytes (parseo cubierto por tests
  unitarios de `parse`, `src/win/netetw.rs:173-198, 200-207`), y la limpieza tras un kill duro
  del proceso (residual hasta el próximo arranque, por diseño).
- ARM64: este paquete solo declara `cfg` implícito vía las crates `windows`; no se verificó
  compilación cruzada (prohibido compilar en este encargo).
- Consistencia visual ventana-real del flujo continuo (el primer punto «del segundo anterior» se
  ve como retardo de 1 s en el gráfico frente al número vivo, por diseño: `README.md:222-224`).
