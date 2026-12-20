# P1 · Arranque y ventana — estudio de código

Alcance leído: `src/main.rs`, `src/args.rs`, `src/app.rs`, `src/rail.rs`, `src/statusbar.rs`,
`src/win/single.rs`, `src/win/elevate.rs`, más los imports directos necesarios para cerrar los flujos:
`src/elevate.rs` (contrato del helper), `src/win/shell.rs` (relanzamiento elevado y `is_elevated`),
`src/empty.rs` y `src/skeleton.rs` (solo el uso que hace `app.rs` para la primera imagen),
`src/state.rs` (`load`/`fit`/`save`), `src/keys.rs` (tabla de teclas que enlaza `app.rs`),
`src/collector.rs` y `src/blocking.rs` (interfaces que consume la ventana).
Regla de fondo del repo: «Nada espera en el hilo de la ventana… la ventana solo dibuja `Snapshot`»
(`AGENTS.md:48`); el propio módulo repite el contrato: «the rail, the active page and the status
bar. It owns the collector's receiving end and forwards each snapshot to the pages» (`src/app.rs:1-2`).

## 1) Propósito del paquete

P1 es el **caparazón** de la aplicación: parsea la línea de comandos, garantiza una sola ventana
por usuario, decide si este arranque es un ayudante elevado sin ventana, abre la ventana en el
sitio que ocupó la vez anterior, y dibuja el marco común (barra de título, rail de navegación,
página activa, barra de estado) alimentado por snapshots que llegan de un hilo colector.

- No lee el sistema en `render` ni en los handlers: recibe `Arc<Snapshot>` por un canal
  (`src/app.rs:368-390`), lo reenvía a las páginas (en la práctica solo a Procesos, ver §4) y
  conserva el último en `last` (`src/app.rs:186`, `src/app.rs:377`).
- Todo arranque que no sea el helper elevado pasa por la misma puerta de instancia única antes de
  abrir ventana (`src/main.rs:58-65`); el helper sale del proceso antes de reclamar el pipe o
  abrir ventana (`src/main.rs:50-56`).
- El marco es `gpui_kit`: la ventana se abre con `gpui_kit::open_window` y el título lo dibuja el
  kit (`src/main.rs:72-75`, `src/main.rs:115-129`).

## 2) Componentes

| Archivo:línea | Rol |
| --- | --- |
| `src/main.rs:1-4` | Binario Windows: subsistema `windows` solo en release; error de compilación fuera de Windows. |
| `src/main.rs:46-56` | `main`: logger, parseo de args, i18n, y salida inmediata del helper elevado (`--replace…` etc.) antes de pipe/ventana. |
| `src/main.rs:58-68` | Espera `--after`, reclama instancia única, fija los args de reinicio elevado, inicializa reglas memorizadas. |
| `src/main.rs:72-89` | Arranque de la app GPUI: assets/iconos, `init`, enlaces de teclas por página (paleta la última), `on_window_closed` que para ETW y sale. |
| `src/main.rs:92-129` | Colocación de la ventana (guardada ajustada a pantallas o centrada), tamaño mínimo, título; abre la ventana creando `TaskManager`. |
| `src/main.rs:130-144` | Tras abrir: activa la app y atiende los «show» de instancias posteriores re-activando la ventana. |
| `src/args.rs:7-17` | `Args`: `lang`, `theme`, `after: Option<u32>`, `job: Option<Job>`. |
| `src/args.rs:19-30` | `restart_args(pid)`: conserva `--lang`/`--theme`, añade `--after <pid>` nuevo (nunca el viejo). |
| `src/args.rs:33-68` | `parse`: acepta `--flag valor` y `--flag=valor`; ignora lo demás y los valores ausentes. |
| `src/app.rs:47-117` | `Page`: las 6 páginas del rail, con etiqueta i18n, id de elemento, icono y clave persistida. |
| `src/app.rs:119-177` | `Device` y helpers (orden CPU/memoria/discos/red/GPU, etiquetas y colores) que consume Rendimiento. |
| `src/app.rs:179-270` | `TaskManager`: estado completo de la ventana (§5). |
| `src/app.rs:273-544` | `TaskManager::new`: tema inicial, vistas de página, lecturas en fondo, colector, ticker de stall, suscripciones, estado inicial. |
| `src/app.rs:550-609` | Pausa/congelado (`set_frozen`/`set_paused`/`ctrl_changed`) y refresco de tema (`refresh_look`). |
| `src/app.rs:612-689` | Sincronización de HyperGlass (fondo) con sondeo por temporizador. |
| `src/app.rs:692-851` | Navegación: `open`, foco por página, búsqueda, dígitos, paleta de comandos y su ejecución, toggle del rail. |
| `src/app.rs:853-962` | Persistencia diferida (`current_state`/`schedule_save`), tiles del strip «Now», panel expandido, primera imagen (`first_data`), lecturas de gráficas. |
| `src/app.rs:967-1030` | Bucle de frames de gráficas (`drive_flow`), modo de movimiento, diálogo de atajo, relanzamiento como administrador. |
| `src/app.rs:1037-1129` | Toggle del reemplazo de Administrador de tareas y «abrir el Administrador real» (ambos delegan en fondo). |
| `src/app.rs:1154-1269` | Barra de título propia: botón del rail, logo/nombre, menú «Task Manager», botón de atajo, botón de elevación. |
| `src/app.rs:1272-1478` | `render`: compone título + rail lateral/inferior + página + barra de estado + paleta; registra handlers de teclado y Ctrl. |
| `src/rail.rs:13-38` | Geometría del rail: 176 px expandido, 52 px colapsado, 44 px abajo; modos según ancho (<900 colapsa, <720 barra inferior). |
| `src/rail.rs:40-69` | `RailState` (página, modo, focos, ancho animado, píldora) y cálculo de etiquetas visibles. |
| `src/rail.rs:88-131` | Cada entrada: clic abre la página, tooltip con nombre+atajo, anillo de foco, icono y nombre. |
| `src/rail.rs:134-181` | `render`: columna izquierda con píldora deslizante, o fila inferior si no cabe. |
| `src/statusbar.rs:18-32` | Barra de 24 px; `is_stale` = más de 3 intervalos del colector sin datos. |
| `src/statusbar.rs:36-49` | Texto derecho: edad de datos si stale; si no, coste de la pasada y uso propio leídos del snapshot. |
| `src/statusbar.rs:51-135` | `render`: contadores a la izquierda (sin snapshot: «collecting»), pausa/orden retenido, insignia de administrador con clic a elevar. |
| `src/win/single.rs:37-71` | `Claim::{First, Shown, Alone}` y `claim()`: decide instancia primera, traspaso o sin pipe. |
| `src/win/single.rs:74-114` | Nombre del pipe por SID, SDDL, `CreateNamedPipeW` (1 instancia, `FIRST_PIPE_INSTANCE`, rechaza clientes remotos). |
| `src/win/single.rs:117-150` | `serve`: hilo `hypertask-single` que acepta conexiones y reenvía cada `show` por un canal `mpsc`. |
| `src/win/single.rs:154-165` | `notify`: localiza el proceso servidor, le cede el foreground y escribe `b"show"`. |
| `src/win/single.rs:168-187` | `user_sid()`: SID del usuario desde el token (`TokenUser`), igual elevado o no. |
| `src/win/single.rs:191-202` | `wait_for_exit(pid)`: espera (máx. 5 s) a que termine la instancia que reinició a esta. |
| `src/win/elevate.rs:20-60` | `quote_args`, `spawn_elevated` (`ShellExecuteExW` + `runas` + `SEE_MASK_NOCLOSEPROCESS`) y `wait_exit_code` (espera infinita + código de salida) para el helper. |
| `src/elevate.rs:22-67` | Constantes de flags y códigos (0 hecho, 1 declinado, 2 rechazado); `run(job)` de un vistazo: niega si no hay elevación. |
| `src/elevate.rs:92-127` | `run_toggle`/`run_open_task_manager` → `run_job`: lanza el exe actual elevado y mapea el código de salida a `Outcome`. |
| `src/win/shell.rs:191-210` | `is_elevated()` vía `TokenElevation` del token del proceso. |
| `src/win/shell.rs:212-246` | `set_restart_args` (guarda una vez) y `relaunch_elevated()` — reinicio completo como administrador con `ShellExecuteW`/`runas`. |
| `src/empty.rs:15-95` | Umbrales de primera imagen: en blanco <150 ms, skeleton hasta 10 s, «stalled» después; `next_change` agenda un único redibujo. |
| `src/skeleton.rs:21-25` | `phase_now`: fase del brillo compartida por todos los skeletons; solo esto consume `app.rs` (`src/app.rs:1363`). |

## 3) Flujo de arranque paso a paso

### 3.1 De la línea de comandos a la primera imagen

1. En release el binario es subsistema Windows (sin consola): `src/main.rs:1`. Fuera de Windows ni
   compila: `src/main.rs:3-4`.
2. Logger con filtro por defecto `warn`: `src/main.rs:47`.
3. `args::parse(env::args().skip(1))`: `src/main.rs:48`. El parser (`src/args.rs:33-68`):
   - Acepta `--lang v` / `--lang=v`, igual `--theme` (`src/args.rs:57-65`) y `--after <pid>`
     numérico (`src/args.rs:41-44`); un `--after` no numérico queda `None` (test `src/args.rs:87-90`).
   - Reconoce los tres flags de trabajo elevado (`src/args.rs:45-56`).
   - Un valor ausente no se traga la opción siguiente (`src/args.rs:62-65`, test `src/args.rs:111-115`).
   - Todo lo desconocido se ignora (`src/args.rs:60`), incluido el primer argumento-ruta que pasa
     Windows cuando HyperTask es el reemplazo IFEO (test `src/args.rs:117-125`).
4. `i18n::init(args.lang)`: `src/main.rs:49`.
5. **Si hay `job`, el proceso termina aquí**: `exit(elevate::run(job))` (`src/main.rs:54-56`). El
   comentario lo declara: el helper «does its one job … and exits before any pipe is claimed or
   window opened, so an elevated start never shows a window of its own» (`src/main.rs:50-53`).
   `elevate::run` se niega a sí mismo sin elevación (`src/elevate.rs:50-54`, §3.3).
6. Si viene `--after <pid>`, espera a esa instancia antes que nada más (`src/main.rs:58-60` →
   `src/win/single.rs:191-202`, §3.2).
7. Instancia única: `claim()` (`src/main.rs:61-65`) devuelve `Shown` (salir sin ventana),
   `First(rx)` (canal de «show») o `Alone` (sin pipe, ventana propia igualmente).
8. Guarda los args del futuro reinicio elevado: `set_restart_args(args.restart_args(pid))`
   (`src/main.rs:66`); `restart_args` conserva idioma/tema y pone `--after` con el PID actual
   (`src/args.rs:21-30`).
9. `rules::init()` lee una vez las reglas por app y se las pasa al colector por canal
   (`src/main.rs:67-68`; el colector confirma el relevo en `src/collector.rs:116-118`).
10. Arranca `gpui_kit::application()` con todos los assets embebidos (`src/main.rs:72-73`) y entra
    en `run`: `gpui_kit::init`, enlaces de teclas de la ventana y de cada página, y los de la
    paleta al final («inside the palette's field its keys win the tie») (`src/main.rs:75-83`).
11. Registra `on_window_closed`: para la sesión ETW (`win::netetw::stop()`) y sale de la app
    (`src/main.rs:84-89`).
12. Carga el estado guardado **una vez**, en este hilo y antes de abrir (`state::load()` vía
    `src/main.rs:92`; `load` lee el fichero tal cual, `src/state.rs:119-122`).
13. Recoge las pantallas (`cx.displays()`, `src/main.rs:93-105`) y coloca la ventana: si el rectángulo
    guardado aún es agarrable en alguna pantalla se restaura (maximizada o no), si no, centrada a
    `DEFAULT_WIDTH × DEFAULT_HEIGHT` = 1100×720 (`src/main.rs:106-114`, `src/state.rs:12-13`).
    Tamaño mínimo 520×420 (`src/main.rs:119`, `src/state.rs:10-11`). Detalle en §7.
14. `open_window` crea `TaskManager::new(theme, saved, window, cx)` (`src/main.rs:127-129`); la
    primera imagen es la de `render` con `last = None` (sin snapshot todavía), lo que la barra de
    estado pinta como «collecting» (`src/statusbar.rs:55-56`) y la página de Rendimiento pinta
    según `first_data` (§4).
15. En paralelo, una tarea espera a que la ventana exista, la trae al frente (`cx.activate(true)`)
    y luego consume el canal de «show»: cada mensaje hace `window.activate_window()` + activar la
    app (`src/main.rs:130-144`). El comentario dice que así se restaura si estaba minimizada
    (`src/main.rs:133-134`); el código solo llama a `activate_window` — qué hace GPUI con una
    ventana minimizada no está en estos ficheros (§9).
16. Dentro de `TaskManager::new` (orden literal): resuelve y aplica el look **antes** de crear las
    vistas hijas, porque estas leen el tema del kit (`src/app.rs:274-279`); el tema pasado por
    `--theme` cubre mientras `look::watch` lee los ajustes de rustyfiles en fondo (`src/app.rs:276-281`).
17. Restaura página, vista de procesos, orden, inspector y columnas desde el estado guardado, con
    defaults si las claves no se reconocen (`src/app.rs:297-308`): página por defecto Procesos,
    vista por defecto `ViewMode::Types`, orden por defecto, columnas por defecto si no hay guardadas.
18. Lee `elevated` una vez (`src/app.rs:306`) y crea las cinco vistas-entidad (Procesos, Servicios,
    Arranque, Conexiones, Sensores), les aplica look y `set_shown` según la página inicial
    (`src/app.rs:309-322`). Rendimiento no es entidad: se dibuja por función solo mientras está
    abierta (`src/app.rs:1352-1368`).
19. Lanza en fondo (vía `blocking::run`, §4.3): reparación+lectura del atajo del menú Inicio
    (`src/app.rs:326-339`), lectura del estado del reemplazo IFEO (`src/app.rs:341-351`) y lectura
    de hardware (`src/app.rs:353-366`, que al llegar se entrega a la vista de Procesos y se guarda).
20. Arranca el colector (`collector::spawn()`, `src/app.rs:368`) y se suscribe a su canal; pone en
    marcha el ticker de 1 s para detectar colector parado (`src/app.rs:392-424`); registra las
    suscripciones de eventos y de ventana (`src/app.rs:426-474`); construye el struct
    (`src/app.rs:478-538`), siembra las lecturas en vacío (`rebuild_readings`, `src/app.rs:539-540`)
    y da el foco a la página (`focus_page`, `src/app.rs:541-542`).

### 3.2 Instancia única: pipe con nombre, SID, reenvío y `--after`

Nombre y per-user (una ventana por usuario, no por máquina):

- El pipe se llama `\\.\pipe\rustyfiles-hypertask-{sid}` (`src/win/single.rs:74-76`), construido
  con el SID del usuario actual (`src/win/single.rs:53-56`).
- El SID sale del token del proceso: `OpenProcessToken(TOKEN_QUERY)` +
  `GetTokenInformation(TokenUser)` + `ConvertSidToStringSidW` (`src/win/single.rs:168-187`). El
  comentario subraya que es «the same elevated or not» (`src/win/single.rs:167`): una instancia
  elevada y una no elevada comparten pipe (mismo usuario).
- Descriptor de seguridad: `D:P(A;;GA;;;SY)(A;;GA;;;{sid})S:(ML;;NW;;;ME)` (`src/win/single.rs:79-81`):
  DACL solo para SYSTEM y para este usuario con acceso total; etiqueta de integridad media con
  política `NW` para que un arranque sin elevar pueda escribir en el pipe de una instancia elevada
  (comentario `src/win/single.rs:78`). El contrato del módulo lo resume: «accepts only this user
  and SYSTEM, never remote clients, and carries a medium integrity label» (`src/win/single.rs:4-6`).
- `CreateNamedPipeW` con `PIPE_ACCESS_INBOUND | FILE_FLAG_FIRST_PIPE_INSTANCE`, modo mensaje
  (tipo+lectura), `PIPE_WAIT`, `PIPE_REJECT_REMOTE_CLIENTS`, máximo 1 instancia, buffer de entrada
  64 bytes (`src/win/single.rs:94-105`).

`claim()` (`src/win/single.rs:47-71`):

1. `HYPERTASK_MULTI_INSTANCE=1` → `Alone` sin tocar el pipe (`src/win/single.rs:50-52`): es la vía
   de laboratorio para tener una copia de prueba junto a la ventana del usuario.
2. Sin SID → `Alone` (`src/win/single.rs:53-55`).
3. Pipe creado → `First(serve(pipe))` (`src/win/single.rs:57-58`).
4. `ERROR_ACCESS_DENIED` o `ERROR_PIPE_BUSY` (ya hay dueño) → intenta `notify(...)`: si escribe,
   `Shown` (este proceso sale); si no, `Alone` (`src/win/single.rs:59-65`).
5. Cualquier otro error → `warn` + `Alone` (`src/win/single.rs:66-69`). La cabecera lo fija como
   norma: «Anything that goes wrong here starts a window of its own instead: a broken pipe must
   never stop Task Manager from opening» (`src/win/single.rs:5-6`).

Servidor (`serve`, `src/win/single.rs:117-150`): hilo propio `hypertask-single`
(`src/win/single.rs:119-121`) en bucle: `ConnectNamedPipe` (tolera `ERROR_PIPE_CONNECTED` y
`ERROR_NO_DATA`, porque el cliente pudo conectar y escribir antes de la llamada,
`src/win/single.rs:123-132`), lee como máximo 16 bytes (`src/win/single.rs:133-136`), desconecta
(`src/win/single.rs:138-140`) y solo si lo leído es exactamente `b"show"` lo reenvía por el canal
`mpsc` (`src/win/single.rs:141-143`). Si el envío falla (la ventana ya no está) el hilo termina
(`src/win/single.rs:141-143`). Si ni siquiera nace el hilo, solo hay un `warn` y el receptor queda
huérfano (`src/win/single.rs:146-149`).

Cliente (`notify`, `src/win/single.rs:154-165`): abre el pipe en escritura, obtiene el PID servidor
con `GetNamedPipeServerProcessId`, le cede el derecho de foreground con
`AllowSetForegroundWindow(server)` y escribe `show`. El porqué está en el comentario: Windows da
el foreground al proceso recién arrancado, no al que está en segundo plano
(`src/win/single.rs:152-153`). La instancia que recibe re-activa su ventana (`src/main.rs:135-142`).

`--after <pid>` (solo lo genera el reinicio como administrador, §3.3): `wait_for_exit` abre el
proceso con `PROCESS_SYNCHRONIZE`, espera hasta 5 s con `WaitForSingleObject` y avisa si sigue
vivo, pero **arranca igualmente** (`src/win/single.rs:191-202`). Su razón: que el nuevo no reclame
el pipe aún ocupado por la ventana que se está cerrando y se devuelva el arranque a sí mismo
(`src/win/single.rs:189-190`). Si el PID ya no existe, `OpenProcess` falla y se sigue sin esperar
(`src/win/single.rs:192-194`). En el arranque esto ocurre **antes** de `claim()`
(`src/main.rs:58-61`).

### 3.3 Elevación como administrador

Hay tres caminos distintos; conviene no confundirlos.

**A) «Run as administrator» — reinicio completo de la app.**
Entrada UI: clic en la insignia de la barra de estado sin elevar (`src/statusbar.rs:105-116`) o
botón escudo en la barra de título, solo si `!elevated` (`src/app.rs:1259-1266`); en ambos casos
`relaunch_elevated`. Este método no llama al sistema en el hilo UI: lanza
`blocking::run("hypertask-elevate", win::shell::relaunch_elevated)` y, al completarse, si arrancó
hace `cx.quit()`, si no empuja un toast de cancelación (`src/app.rs:1017-1030`).
`win::shell::relaunch_elevated` (`src/win/shell.rs:228-246`) ejecuta el exe actual con verbo
`runas` vía `ShellExecuteW` y parámetros construidos con `quote_args` desde `RESTART_ARGS`
(`src/win/shell.rs:233-234`); devuelve `false` si el usuario declina el prompt (resultado ≤ 32,
`src/win/shell.rs:245`). Esos parámetros los fijó `main` al arrancar: idioma/tema conservados y
`--after <mi PID>` (`src/main.rs:66`, `src/args.rs:21-30`). La nueva instancia espera a que la
antigua muera (paso 6) y solo entonces reclama el pipe. Obsérvese la asimetría con el camino B:
aquí **no hay handle de proceso ni espera**; el éxito se infiere de `>32` y la ventana vieja se
cierra acto seguido sin confirmar que la nueva haya abierto ventana (si la nueva fallara después,
solo quedaría el detalle en §9).

**B) Helper elevado de un solo trabajo (sin ventana).**
Flags `--replace-task-manager` / `--restore-task-manager` / `--open-task-manager`
(`src/elevate.rs:22-24`, parseados en `src/args.rs:45-56`). `main` lo ejecuta y sale con su código
**antes** de pipe y ventana (`src/main.rs:54-56`). `elevate::run` exige elevación real y se niega
sin ella devolviendo 2 (`src/elevate.rs:50-54`): «so the flag can never be used to write the value
quietly» (`src/elevate.rs:46-49`). Códigos: 0 hecho, 1 declinado/fallo de arranque, 2 rechazado
(registro ajeno o escritura fallida) (`src/elevate.rs:9-10`, `src/elevate.rs:27-29`). Matiz: `run`
solo produce 0 o 2; el 1 aparece cuando el **lanzamiento** falla (prompt declinado), mapeado en
quien lanza (§3.3 C).
Lanzamiento desde la UI (reemplazo de Task Manager): diálogo de confirmación primero
(`src/app.rs:1053-1103`); al aceptar, `blocking::run("hypertask-replace", … run_toggle …)` en un
hilo (`src/app.rs:1064-1067`). `run_job` toma `current_exe`, compone flag + `--lang`/`--theme`
descartando valores vacíos o con `"` (`src/elevate.rs:106-122`), los cita con `quote_args`
(`src/win/elevate.rs:20-22`) y llama a `spawn_elevated`: `ShellExecuteExW` con
`SEE_MASK_NOCLOSEPROCESS` y verbo `runas` (`src/win/elevate.rs:26-43`); el comentario explica por
qué no `ShellExecuteW`: no devuelve handle y el helper no enseña ventana que buscar
(`src/win/elevate.rs:5-9`). Sin handle (prompt declinado = `ERROR_CANCELLED`) → `None` →
`Outcome::Declined` (`src/win/elevate.rs:38-41`, `src/elevate.rs:123-125`). Con handle,
`wait_exit_code` espera **sin timeout** (`u32::MAX`) y lee el código (`src/win/elevate.rs:46-60`);
el mapeo código→`Outcome` manda cualquier cosa que no sea 0/1 a `Refused` (`src/elevate.rs:79-86`).
Al terminar, la app **relee la verdad del registro en fondo** antes de fiarse del resultado
(`src/app.rs:1071-1079`) y muestra toast según `Done`/`Declined`/`Refused` (`src/app.rs:1081-1096`).
Si el valor IFEO es de otro programa, la ventana ni siquiera ofrece el toggle: toast y retorno
(`src/app.rs:1040-1044`); si aún no se leyó (`None`), silencio y nada (`src/app.rs:1046-1047`).

**C) Abrir el Administrador de tareas real.**
Desde el menú de la barra de título (`src/app.rs:1235-1247`) → `open_windows_task_manager`, que
también delega en `blocking::run` (`src/app.rs:1112-1129`). El trabajo real vive en `win::shell`
(acoplamiento, §8); si el arranque directo es rechazado por necesitar elevación, delega en el mismo
helper elevado con `--open-task-manager` (`src/win/shell.rs:85-91`, `src/win/shell.rs:175-177`).

**Ya elevado.** `is_elevated()` lee `TokenIsElevated` del token del proceso
(`src/win/shell.rs:191-210`). Con elevación, la barra de estado muestra escudo+«admin» sin clic
(`src/statusbar.rs:98-103`) y el botón de título ni aparece (`src/app.rs:1259-1266`). El helper,
en cambio, solo trabaja elevado (`src/elevate.rs:50-54`). El estado se lee una vez, al crear la
ventana (`src/app.rs:306`), y no se refresca: si el token cambiara en vida (no hay código que lo
haga), la insignia mentiría por diseño de lectura única — afirmación de ausencia en estos ficheros.

## 4) Flujo de la ventana

### 4.1 Composición (`render`, `src/app.rs:1272-1478`)

Cada `render` recalcula el modo de movimiento (con animaciones desactivadas las gráficas no fluyen:
`ChartMode::Off`, `src/app.rs:1276-1278`) y lo propaga a Procesos/Servicios/Arranque/Conexiones vía
`set_motion` (`src/app.rs:1279-1282`). Prepara el `Drawing` de gráficas (deslizamiento según
`flow`, paso más ancho que reportan las propias gráficas, `src/app.rs:1283-1292`), anima el strip
«Now» por muelle y pide frames solo mientras algo se mueve realmente
(`src/app.rs:1294-1316`, `src/app.rs:1382-1384`). Las vistas de tabla se insertan con `.cached(...)`
para no re-disponerlas cuando las gráficas piden frames a cada paso
(`src/app.rs:1320-1346`). La página activa se monta así:

- Procesos: strip «Now» (si cabe) + tabla cacheada (`src/app.rs:1322-1343`).
- Servicios / Arranque / Conexiones: entidad cacheada a pantalla completa (`src/app.rs:1344-1346`).
- Sensores: en cada render empuja el MHz actual del snapshot a la vista y la dibuja sin cachear
  (`src/app.rs:1347-1351`).
- Rendimiento: función `perf::render` construida solo mientras está abierta — «a hidden page does
  no work» (`src/app.rs:1352-1368`).

El marco final es: `TitleBar` (con el `title_bar` propio) → fila con rail lateral (o inferior) y
contenido animado al entrar (sube 10 px y se desvanece, `src/app.rs:1462-1471`) → barra de estado →
paleta por encima de todo, título incluido (`src/app.rs:1445-1477`). El contenido usa el contexto
de teclado `TaskManager` (`src/app.rs:1416`) y fuentes tabulares para que las cifras no se kernen
(`src/app.rs:1442-1444`).

Barra de título propia (`title_bar`, `src/app.rs:1154-1269`): a la izquierda, botón de colapsar el
rail (solo si el ancho alcanza `COLLAPSE_BELOW`, `src/app.rs:1166-1189`) con el panel girando medio
vuelta al cerrar, logo 16 px y el nombre en minúscula negrita (`src/app.rs:1190-1196`). A la
derecha: menú «Task Manager» (abrir el real; reemplazar/restaurar según estado; si es de otro
programa, ítem deshabilitado que lo dice; si aún no se leyó, sin ítem) (`src/app.rs:1200-1248`),
botón de la tecla de atajo (`src/app.rs:1253-1258`) y, si no está elevado, botón de elevar
(`src/app.rs:1259-1266`).

### 4.2 Rail y navegación

- Páginas en orden: Procesos, Rendimiento, Arranque, Servicios, Conexiones, Sensores
  (`src/app.rs:49-66`), cada una con icono, id y clave estable aunque cambie el texto traducido
  (`src/app.rs:68-116`).
- Ancho según ventana: <720 px el rail va abajo (44 px); <900 px o elección del usuario, solo
  iconos (52 px); si no, expandido (176 px) (`src/rail.rs:13-19`, `src/rail.rs:30-38`). La elección
  del usuario es `rail_collapsed`, persistida (`src/app.rs:241`, `src/app.rs:858`); el botón de la
  barra de título la conmuta (`toggle_rail`, `src/app.rs:847-851`) y el ancho se anima por muelles
  (`src/app.rs:1379-1384`).
- Cada entrada es foco real (`track_focus` si hay handle, `src/rail.rs:113`), con anillo visible
  (`src/rail.rs:114`), tooltip «nombre (atajo)» siempre visible (`src/rail.rs:93-96`,
  `src/rail.rs:127-128`) y clic que llama a `open` (`src/rail.rs:129`). La cabecera afirma que
  Tab llega y Enter/Espacio abre (`src/rail.rs:1-3`), pero **en `rail.rs` no hay handler de
  teclado**: la activación por Enter/Espacio dependería de la semántica de `div` focuseable de
  GPUI, no verificable en este paquete (§9).
- La píldora del activo se desliza por muelle entre entradas en modo lateral
  (`src/rail.rs:154-164`, `src/app.rs:1380`); en modo inferior la píldora va bajo el icono de la
  propia entrada (`src/rail.rs:116`, `src/rail.rs:74-81`).

### 4.3 Teclado

Tabla única en `keys.rs` (`src/keys.rs:33-49`), registrada en `main` antes que la paleta
(`src/main.rs:76-83`) y escuchada en la raíz de la ventana (`src/app.rs:1417-1438`):

- Ctrl+1…9 → página por dígito; si el dígito no nombra página, no pasa nada
  (`src/app.rs:737-741`; mapeo en `src/keys.rs:52-55`).
- Ctrl+Tab / Ctrl+Shift+Tab → siguiente/anterior con vuelta (`src/keys.rs:58-62`,
  `src/app.rs:1426-1433`).
- Ctrl+F y `/` → buscar en la página (donde la haya); `/` solo fuera de campos de texto
  (`src/keys.rs:48`, `src/app.rs:726-734`). Rendimiento y Sensores no tienen buscador: no-op
  (`src/app.rs:731`).
- Ctrl+K → paleta (`src/app.rs:756-787`, §4.5).
- Ctrl mantenido (no es acción, es `on_modifiers_changed`, `src/app.rs:1436-1438`): tras 300 ms
  (`src/keys.rs:124`) con Ctrl aún pulsado y sin otra tecla, pausa las páginas
  (`src/app.rs:571-590`); soltar reanuda salvo «Freeze all». Si la ventana pierde actividad con
  Ctrl en hold sin congelar, la pausa termina (`src/app.rs:451-455`).

`open(page)` (`src/app.rs:692-711`): cierra la paleta si está arriba, reinicia la animación de
entrada si la página cambia, fija `page`, avisa `set_shown` a Servicios/Arranque/Sensores/
Conexiones, **da el foco a la página** (tabla, panel de Rendimiento o nada en Sensores,
`src/app.rs:713-723`), agenda guardado y notifica. Nótese que Procesos y Rendimiento no reciben
`set_shown` aquí: Procesos no lo usa en este fichero y Rendimiento se construye al vuelo.

### 4.4 Handlers y qué NO hacen en el hilo UI

Regla: ningún handler lee registro, procesos, archivos ni COM; todo trabajo de sistema va al
colector (hilo `hypertask-collector`, canal con capacidad 1 que **descarta** snapshots si la UI va
por detrás: `src/collector.rs:111-153`) o a `crate::blocking::run`, que crea un hilo con nombre y
devuelve el resultado como futuro (`src/blocking.rs:9-22`). Inventario de lo que los handlers de
P1 sí hacen (todo en memoria o delegando):

- Cambiar de página, foco, pausas/congelado: solo estado + `notify` (`src/app.rs:550-568`,
  `src/app.rs:692-711`).
- Recibir snapshot: `histories.push` siempre (aunque esté pausado, para que gráficas e historial
  no tengan agujero), y si no hay pausa, reenviar a la vista de Procesos, guardar `last`, alimentar
  el flujo de gráficas y reconstruir lecturas (`src/app.rs:369-390`). En pausa, la vista no recibe
  nada y `last` tampoco se toca (`src/app.rs:373-377`).
- Eventos de las vistas hijas: modo/orden/columnas e inspector se copian y agendan guardado
  (`src/app.rs:428-437`); «Freeze all» se propaga (`src/app.rs:439`, `src/app.rs:550-554`); abrir
  dispositivo salta a Rendimiento con el panel abierto (`src/app.rs:441-443`, `src/app.rs:900-904`).
- Persistir: `schedule_save` espera 600 ms de debounce y lanza `blocking::run` para escribir
  (`src/app.rs:867-888`); el guardado final al cerrar crea un hilo `hypertask-state-exit` y espera
  como máximo 400 ms (`src/app.rs:459-473`). El disco nunca se toca en el hilo de la interfaz
  salvo esa espera acotada al salir.
- Elevación y toggles de sistema: delegados a `blocking::run` con nombre propio
  (`src/app.rs:842`, `src/app.rs:1018`, `src/app.rs:1064`, `src/app.rs:1113-1114`).
- Sondeos periódicos que despiertan la UI: ticker de stall 1 s (`src/app.rs:394-424`), redibujo de
  skeleton/stall (`src/app.rs:935-950`), frames de gráficas (`src/app.rs:967-985`), sondeo de
  HyperGlass 50/500 ms (`src/app.rs:659-689`). Todos acaban en `update`/`notify` si la entidad vive.

Matices honestos (llamadas al sistema **sí** ejecutadas en el hilo de creación/UI, fuera de
`render`):

- `is_elevated()` se llama directamente en `TaskManager::new` (`src/app.rs:306`): consulta el token
  (`src/win/shell.rs:191-210`). Es una sola consulta al abrir, no por frame.
- `state::load()` lee el fichero en el hilo de la app antes de abrir la ventana (`src/main.rs:92`,
  `src/state.rs:119-122`); su propio comentario lo asume: «Read once at the start… a small local
  file» (`src/state.rs:119`).
- `render` llama a métodos de vistas hijas que leen estado en memoria (`sorting_held`,
  `src/app.rs:1408`; `set_cpu_mhz`, `src/app.rs:1349`; `set_motion`, `src/app.rs:1279-1282`): no se
  observa llamada al sistema en P1, pero el interior de esas vistas está fuera del paquete (§9).
- La barra de estado busca el propio proceso **dentro del snapshot en memoria**
  (`src/statusbar.rs:40-47`), sin API nueva.

### 4.5 Paleta de comandos (Ctrl+K)

`toggle_palette` (`src/app.rs:756-787`): si está arriba, la cierra. Si no, construye el índice
**solo con memoria** — comandos filtrados por `available(contexto)` (página, pausa, rail, inspector,
elevado: `src/app.rs:744-752`), el último snapshot y la lista de servicios ya leída
(`src/app.rs:761-765`) — por eso «opens at once» (`src/app.rs:754-755`). Al ejecutar, primero
devuelve el foco a la página y luego `run` (`src/app.rs:769-775`): `Command` se despacha igual que
teclas/botones (`src/app.rs:827-845`); un proceso se revela en su página y solo entonces se aplica
la acción, con toast «already ended» si el proceso ya no está o el PID es de otro
(`src/app.rs:793-808`); un servicio igual, con toast si desapareció de la lista
(`src/app.rs:810-823`). Al cerrarse sin ejecutar nada, el foco vuelve a la página
(`src/app.rs:776-783`).

### 4.6 Barra de estado

`statusbar::render` (`src/statusbar.rs:51-135`) sobre el snapshot en memoria: a la izquierda, sin
snapshot «collecting»; con snapshot, procesos, hilos, handles y tiempo activo
(`src/statusbar.rs:55-65`). A la derecha: si los datos llevan >3 intervalos sin refrescar y no hay
pausa, edad en ámbar (`src/statusbar.rs:30-49`, `src/statusbar.rs:63-64`); si no, coste de la
pasada del colector y uso propio si el snapshot trae este proceso (`src/statusbar.rs:40-47`).
Chips con icono **y** texto para «pausado» (Ctrl) y «orden retenido» solo en Procesos
(`src/statusbar.rs:67-96`, alimentado en `src/app.rs:1407-1409`). La insignia de privilegio cierra
la fila: elevado → escudo con check, sin acción; no elevado → escudo clicable que relanza como
administrador, con tooltip (`src/statusbar.rs:97-117`).

### 4.7 Primera imagen (sin snapshot)

`first_data` (`src/app.rs:935-950`) alimenta el cuerpo que Rendimiento dibuja: con `last = None`
usa `empty::layout` con `loaded=false, waited=desde born, rows=1, error=None`
(`src/app.rs:936-937`), lo que da Blank <150 ms, Skeleton 150 ms–10 s y Stalled ≥10 s
(`src/empty.rs:15-20`, `src/empty.rs:71-76`). Agenda **un** temporizador hasta el próximo cambio
(`empty::next_change`, `src/empty.rs:82-90`) y no más (`src/app.rs:938-948`). La página de
Rendimiento pide frames solo mientras el skeleton brille y haya movimiento permitido
(`src/app.rs:1313-1316`, `src/empty.rs:92-95`); el brillo comparte fase global
(`src/skeleton.rs:21-25`). Este `Body` solo llega a Rendimiento (`src/app.rs:1362`); el resto de
páginas resuelven su vacío con sus propios `empty` (§8).

## 5) Datos/estado que vive en la ventana y su ciclo de vida

`TaskManager` (`src/app.rs:179-270`) nace en `new` y no se recrea: las vistas hijas son entidades
creadas una vez (`src/app.rs:181-185`, `src/app.rs:309-322`) y `open` solo les manda `set_shown`/foco
(`src/app.rs:704-708`). Grupos y ciclo:

- **Snapshot e historias**: `last: Option<Arc<Snapshot>>` empieza `None` (`src/app.rs:485`), se fija
  con cada snapshot no pausado (`src/app.rs:377`) y nunca se limpia (en pausa conserva el último a
  propósito, `src/app.rs:373-375`). `histories` se alimenta **siempre**, incluso en pausa
  (`src/app.rs:372`), para que gráficas e historial guardado no tengan hueco (`src/app.rs:235-236`).
  `readings`/`panel_caches` se reconstruyen por muestra y se podan a los dispositivos vigentes
  (un disco retirado no deja cachés): `src/app.rs:953-962`.
- **Página y rail**: `page` restaurada o Procesos (`src/app.rs:297`); `rail_collapsed` restaurado
  (`src/app.rs:522`) y conmutado por `toggle_rail` (`src/app.rs:847-851`); `rail_focus` es un
  `FocusHandle` por página creado en `new` (`src/app.rs:243`, `src/app.rs:523`); los muelles del
  rail/píldora/página (`src/app.rs:224-228`) se animan en `render` y piden frames solo si corren
  (`src/app.rs:1379-1384`).
- **Vista de Procesos recordada**: `view` (modo+orden), `columns`, `inspector` nacen del estado
  guardado (`src/app.rs:298-308`) y se actualizan solo por eventos de la vista
  (`src/app.rs:428-437`). Todo ello entra en `current_state` para persistir
  (`src/app.rs:854-865`: ventana, página, rail, modo, orden, inspector+ancho, columnas).
- **Pausa**: `paused` (Ctrl mantenido o congelado) y `frozen` (decisión del usuario, solo sale
  pulsándolo otra vez) (`src/app.rs:237-239`, `src/app.rs:548-568`). Al pausar, el flujo de
  gráficas se congela; al reanudar, se reinicia y se reconstruyen lecturas (`src/app.rs:559-565`).
  `hold` (`HoldPause`, `src/app.rs:245`) decide si un Ctrl es atajo o pausa y se alimenta también
  con `observe_keystrokes` (`src/app.rs:457`).
- **Ventana geométrica**: `window_state` se siembra al crear (`src/app.rs:525`) y se actualiza en
  cada cambio de bounds (`src/app.rs:445-449`); un maximizado guarda el rectángulo al que vuelve
  (`src/app.rs:1132-1147`).
- **Tema y fondo**: `look`/`sources` se siembran del argumento de startup (`src/app.rs:276-279`) y
  los refresca el watcher de ajustes de rustyfiles o el cambio de apariencia del sistema
  (`src/app.rs:281-295`); `refresh_look` solo reaplica si cambia el look o la fuente
  (`src/app.rs:592-609`). `glass*` sigue el ciclo de HyperGlass: arranque, sondeo y caída a Mica si
  falla (`src/app.rs:217-223`, `src/app.rs:611-689`).
- **Lecturas asíncronas de arranque**: `hardware`, `shortcut`, `replacement` son `None` hasta que
  su futuro en fondo entrega (`src/app.rs:191-192`, `src/app.rs:265-269`, entregas en
  `src/app.rs:332-339`, `src/app.rs:343-351`, `src/app.rs:353-366`). Mientras tanto la UI muestra
  ausencia honesta: sin ítem de reemplazo en el menú (`src/app.rs:1232-1233`) o toggle sin efecto
  (`src/app.rs:1046-1047`).
- **Paleta**: `palette: Option<Entity>` + suscripción + marca de si ejecutó algo
  (`src/app.rs:255-259`); se crea en `toggle_palette` y se libera al llegar el evento `Gone`
  (`src/app.rs:785`, `src/app.rs:776-783`). El comentario advierte que la entidad «se queda un
  momento» tras cerrarse (desvaneciéndose); el cierre efectivo lo dispara el evento `Gone` de la
  paleta, no P1.
- **Guardado**: `save_armed` hace de debounce (600 ms, `src/app.rs:45`, `src/app.rs:869-888`); al
  soltar la entidad, `on_release` guarda lo pendiente en un hilo esperando ≤400 ms
  (`src/app.rs:459-473`). La escritura es atómica por temporal+rename en `state::save`
  (`src/state.rs:124-133`), y si no hay ruta (`path() = None`) simplemente no guarda
  (`src/app.rs:460`, `src/app.rs:878`).
- **Colector y suscripciones**: el receptor vive en la tarea de `src/app.rs:369-390`; si la entidad
  murió (`update` devuelve error) el bucle sale y al caer el receptor el colector termina porque su
  `try_send` falla (`src/app.rs:383-385`, `src/collector.rs:138-142`). Todas las suscripciones se
  conservan en `_subs` (`src/app.rs:264`, `src/app.rs:537`); las tareas de fondo con `let _ =
  cx.spawn` desatendidas terminan al morir la entidad por el mismo mecanismo `update`→error
  (p. ej. el watcher de look, `src/app.rs:288-290`).
- **Tiempos de primera imagen**: `born` (al crear, `src/app.rs:261`, `src/app.rs:533`) y
  `wait_armed` (un solo temporizador pendiente, `src/app.rs:262-263`, `src/app.rs:938-948`).

## 6) Llamadas a Windows (API, propósito, hilo)

| API | Propósito | Dónde corre |
| --- | --- | --- |
| `OpenProcessToken` + `GetTokenInformation(TokenUser)` + `ConvertSidToStringSidW` (`src/win/single.rs:171-182`) | SID del usuario para nombrar el pipe por usuario | Hilo principal, en `claim()` antes de abrir ventana (`src/main.rs:61`) |
| `ConvertStringSecurityDescriptorToSecurityDescriptorW` (`src/win/single.rs:86`) | SDDL → descriptor (solo SYSTEM+usuario, integridad media NW) | Hilo principal, en `create()` (`src/win/single.rs:83-88`) |
| `CreateNamedPipeW` (`src/win/single.rs:95-105`) | Reclamar instancia única (mensaje, 1.º, sin clientes remotos) | Hilo principal, pre-ventana |
| `ConnectNamedPipe` + lectura por handle crudo (`File::from_raw_handle`+`forget`) + `DisconnectNamedPipe` (`src/win/single.rs:126-140`) | Atender «show» de arranques posteriores | Hilo `hypertask-single` (`src/win/single.rs:119-121`) |
| `OpenOptions::write` sobre el pipe + `GetNamedPipeServerProcessId` + `AllowSetForegroundWindow` (`src/win/single.rs:155-164`) | Traspasar el arranque a la instancia viva y dejarla traer su ventana al frente | Hilo principal de la 2.ª instancia, pre-salida |
| `OpenProcess(PROCESS_SYNCHRONIZE)` + `WaitForSingleObject(5 s)` + `CloseHandle` (`src/win/single.rs:192-201`) | `--after`: no pelear por el pipe con la ventana que se cierra | Hilo principal, antes de `claim()` (`src/main.rs:58-60`) |
| `ShellExecuteExW` verbo `runas`, `SEE_MASK_NOCLOSEPROCESS` (`src/win/elevate.rs:38`) | Lanzar el helper elevado (reemplazo / abrir Task Manager real) con handle esperable | Hilo `hypertask-replace` vía `blocking::run` (`src/app.rs:1064-1067`), o hilo de apertura de TaskMgr (`src/app.rs:1113-1114`) |
| `WaitForSingleObject(INFINITE)` + `GetExitCodeProcess` + `CloseHandle` (`src/win/elevate.rs:47-59`) | Esperar al helper y leer 0/1/2 | Mismo hilo en fondo; nunca el UI |
| `ShellExecuteW` verbo `runas` (`src/win/shell.rs:236-244`) | Reinicio completo como administrador (sin handle: éxito = `>32`) | Hilo `hypertask-elevate` vía `blocking::run` (`src/app.rs:1018`) |
| `OpenProcessToken` + `GetTokenInformation(TokenElevation)` (`src/win/shell.rs:194-208`) | `is_elevated()`: insignia, botón de título y puerta del helper | Creación de la ventana (`src/app.rs:306`) y proceso helper (`src/elevate.rs:51`) |
| `CreateProcessW(DEBUG_ONLY_THIS_PROCESS)` + `DebugActiveProcessStop` (`src/win/shell.rs:139-167`) | Abrir el `taskmgr.exe` real saltándose el valor IFEO (desacoplado, §8) | Hilo `hypertask-win-taskmgr` o proceso helper elevado |
| `GetSystemDirectoryW` (`src/win/shell.rs:180-188`) | Ruta del `taskmgr.exe` del sistema | Hilo en fondo (el anterior) |

Notas de higiene visibles en el código: el descriptor SDDL se libera con `LocalFree` tras crear el
pipe (`src/win/single.rs:107-109`), el string del SID igual (`src/win/single.rs:184`), el token se
cierra en ambos lectores (`src/win/single.rs:176`, `src/win/shell.rs:207`), y el handle del helper
se cierra siempre en `wait_exit_code` (`src/win/elevate.rs:56-58`).

## 7) Casos borde y ramas

Instancia única:

- **Sin pipe posible, ventana igualmente**: env de laboratorio (`src/win/single.rs:50-52`), sin SID
  (`src/win/single.rs:53-55`), error de creación distinto de denied/busy (`src/win/single.rs:66-69`),
  o `notify` incapaz de escribir (`src/win/single.rs:59-64`) → `Alone` y ventana propia. Por la
  rama 4 también es posible **duplicar ventana** si el segundo arranque recibe un error de creación
  que no es `ACCESS_DENIED`/`PIPE_BUSY`: el código no reintenta.
- **Hilo servidor que no nace**: solo `warn`; se devuelve igualmente el receptor
  (`src/win/single.rs:146-149`), que quedará sin mensajes para siempre — la ventana funciona, pero
  los arranques posteriores no podrán traerla al frente por esta vía.
- **Segunda instancia frente a instancia elevada**: el SDDL con etiqueta media `NW` permite escribir
  al no elevado (`src/win/single.rs:78-81`) y `AllowSetForegroundWindow` le cede el foreground al
  servidor (`src/win/single.rs:159-162`). El mensaje solo vale si es exactamente `show`;
  cualquier otra cosa se lee y se descarta (`src/win/single.rs:133-143`).
- **Cliente que escribe y cierra antes del `ConnectNamedPipe`**: se tolera vía
  `ERROR_PIPE_CONNECTED`/`ERROR_NO_DATA` y los bytes siguen ahí para leerlos
  (`src/win/single.rs:124-132`).

Elevación (`--after` y compañía):

- **`--after` con PID muerto**: no espera (`src/win/single.rs:192-194`). **Con PID vivo tras 5 s**:
  avisa y sigue — la ventana anterior aún puede estar cerrándose; si para entonces no soltó el
  pipe, `claim()` puede devolver `Shown` y este arranque desaparecer sin ventana (consecuencia
  leída del código: `src/main.rs:61-65`; no observada en ejecución).
- **`--after` inválido / sin valor**: `parse` lo deja `None` (`src/args.rs:41-44`) y no hay espera.
- **Prompt UAC declinado en el reinicio (A)**: `relaunch_elevated` devuelve `false`
  (`src/win/shell.rs:245`), la ventana vieja **se queda abierta** con toast
  (`src/app.rs:1020-1026`).
- **Prompt declinado en el helper (B)**: `spawn_elevated` → `None` → `Declined`
  (`src/win/elevate.rs:38-41`, `src/elevate.rs:123-125`); la app relee el registro igualmente y
  avisa de cancelación (`src/app.rs:1071-1092`). Un helper que corre y rechaza (p. ej. IFEO ajeno)
  mapea a toast de error (`src/app.rs:1093-1095`).
- **Helper lanzado sin elevarse** (alguien pasa el flag a mano): `run` devuelve 2 sin tocar nada
  (`src/elevate.rs:50-54`); hay test dedicado que solo se activa sin elevación
  (`src/elevate.rs:133-141`).
- **Valor IFEO de otro programa**: la UI no ofrece toggle y dispara toast de aviso
  (`src/app.rs:1040-1044`); en el menú, ítem deshabilitado que lo nombra (`src/app.rs:1228-1231`).
- **Aún sin leer el reemplazo**: sin ítem en el menú (`src/app.rs:1232-1233`) y toggle mudo
  (`src/app.rs:1046-1047`) — ausencia de estado, no de error.

Colocación de ventana fuera de pantalla:

- `state::fit` (`src/state.rs:138-153`) descarta el rectángulo si algún valor no es finito o el
  tamaño supera 16384 (`src/state.rs:141-144`), lo ajusta a mínimo 520×420 (`src/state.rs:145`), y
  exige que la franja de título (40 px) pise alguna pantalla con ≥120 px de ancho y ≥20 px de alto
  (`src/state.rs:146-152`). Si no cumple, `main` usa ventana centrada (`src/main.rs:106-114`); si
  cumple, restaura también el maximizado (`src/main.rs:109-112`). El comentario lo ata al motivo:
  un monitor desenchufado no debe dejar la ventana inalcanzable (`src/state.rs:135-137`).
- Estado guardado ilegible o ausente → `State::default()` (`src/state.rs:120-122`): página
  Procesos, ventana centrada, rail según elección por defecto (`src/app.rs:297`, `src/app.rs:522`).

Datos y foco:

- **Colector parado**: la UI no se entera por el canal; el ticker de 1 s redibuja solo si hay
  snapshot y lleva >3 intervalos (§4.4, `src/statusbar.rs:30-32`). Si el colector duerme a
  propósito (ventana oculta), hay 3 s de gracia antes de decir «stale»
  (`src/app.rs:397-406`); con la ventana pausada nunca se marca stale (`src/app.rs:408-417`).
- **Primera imagen que no llega**: Blank → Skeleton → Stalled, con un único redibujo agendado por
  umbral (`src/app.rs:938-948`); tras el stall no queda ningún temporizador
  (`src/empty.rs:80-90`, test `src/empty.rs:179-184`).
- **Ctrl perdido entre ventanas**: al perder activación, un hold sin congelar se libera
  (`src/app.rs:450-455`); «Freeze all» sobrevive a soltar Ctrl y a salir de la ventana
  (`src/app.rs:586-589`, `src/app.rs:452`).
- **Paleta sobre proceso/servicio desaparecido**: toast informativo y la acción no se ejecuta
  (`src/app.rs:796-799`, `src/app.rs:812-815`).
- **Rail en ventana estrecha**: la elección del usuario manda solo si hay sitio; <900 colapsa y
  <720 pasa abajo aunque el usuario pidiera expandido (`src/rail.rs:30-38`, tests
  `src/rail.rs:187-205`); el botón de la barra de título desaparece bajo 900
  (`src/app.rs:1377`, `src/app.rs:1166-1167`).
- **Sin ruta de estado**: no se guarda nada ni al cambiar ni al salir (`src/app.rs:460`,
  `src/app.rs:878`, `src/state.rs:102-104`).

## 8) Acoplamientos con otros paquetes

P1 no contiene páginas ni lecturas; es el marco que las enchufa. Dependencias directas:

- **Colector**: `collector::spawn()` entrega `Receiver<Arc<Snapshot>>` con canal 1 y descarte si la
  UI va detrás (`src/app.rs:368`, `src/collector.rs:111-153`); P1 usa `Snapshot` en
  `last`, `histories.push`, `devices()` (discos del snapshot, `src/app.rs:145-150`) y la barra de
  estado (`taken`, `collect_ms`, `procs` propio: `src/statusbar.rs:40-63`). `INTERVAL` define el
  umbral stale (`src/statusbar.rs:31`); `collector::asleep()` alimenta la gracia del ticker
  (`src/app.rs:401`).
- **`blocking::run`**: único puente hilo→UI para atajo, IFEO, hardware, elevación, reemplazo,
  services.msc, guardado y Task Manager real (`src/blocking.rs:9-22`; usos en `src/app.rs:326`,
  `342`, `353`, `842`, `880`, `1018`, `1064`, `1072`, `1113`).
- **Vistas de página**: se crean y reciben look en `new` (`src/app.rs:309-322`), eventos
  (`ViewChanged`, `InspectorChanged`, `FreezeAll`, `OpenDevice`: `src/app.rs:426-443`), foco y
  búsqueda (`src/app.rs:713-734`), `set_shown`/`set_motion` (`src/app.rs:704-707`,
  `src/app.rs:1279-1282`), snapshot solo Procesos (`src/app.rs:376`), y hardware solo Procesos
  (`src/app.rs:360`). Rendimiento se dibuja por función con `readings`, `hour`, foco propio y
  `first_data` (`src/app.rs:1353-1368`).
- **Paleta + registro de comandos**: `registry::Context` se construye del estado de la ventana
  (`src/app.rs:744-752`), los comandos se filtran por disponibilidad y el índice se alimenta del
  snapshot y de `services.palette_list` (`src/app.rs:761-765`); las acciones terminan llamando a
  métodos públicos de Procesos/Servicios (`src/app.rs:790-845`).
- **Estado (`state`)**: `load` al arrancar (`src/main.rs:92`), `fit` con las pantallas
  (`src/main.rs:106`), `path`/`save` diferidos; los campos guardados son solo los de
  `current_state` (`src/app.rs:854-865`).
- **Tema (`look`)**: siembra por `--theme` (`src/app.rs:276-279`), watcher de ajustes de
  rustyfiles y observador de apariencia (`src/app.rs:281-295`), propagación de look a las cinco
  vistas (`src/app.rs:601-605`); HyperGlass se apaga/enciende según el look (`src/app.rs:611-637`).
- **Windows (`win`)**: `shell::is_elevated/set_restart_args/relaunch_elevated` (este paquete),
  `shortcut::repair/state` (`src/app.rs:326-331`), `replace::replacement` (`src/app.rs:342`),
  `hwinfo::read/class_counts` (`src/app.rs:353-357`), `netetw::stop` al cerrar
  (`src/main.rs:86`) y `shell::open_windows_task_manager` con su fallback elevado
  (`src/win/shell.rs:85-91`).
- **Teclas (`keys`)**: tabla y contexto enlazados en `main` y escuchados en la raíz
  (`src/main.rs:76-83`, `src/app.rs:1416-1438`); P1 no define atajos propios fuera de esa tabla,
  salvo los botones (rail, paleta) y Ctrl-mantenido.
- **Gráficas/animación (`chart`, `motion`)**: `Flow`/`Drawing`/`PathCache` consumidos en
  `render` y `drive_flow` (`src/app.rs:1283-1311`, `src/app.rs:967-985`); los muelles de rail y
  página viven en `TaskManager` (`src/app.rs:211-228`).
- **i18n (`text`)**: todo texto visible pasa por `text::…` (etiquetas de página
  `src/app.rs:68-77`, barra de estado `src/statusbar.rs:56-114`, título `src/main.rs:121`).
- **Vacío/skeleton (`empty`, `skeleton`)**: solo para la primera imagen de Rendimiento (§4.7);
  el resto de páginas usan el mismo módulo por su cuenta, fuera de P1.

## 9) No verificado

Este estudio es **solo lectura de código** (sin compilar ni ejecutar, por encargo). Por tanto no
consta verificado en ejecución nada de lo siguiente; queda como afirmación de código, no de hecho:

- Que la ventana abra, se coloque bien con varias pantallas/DPI, se restaure maximizada, o que
  `activate_window` saque de minimizado una ventana recibiendo `show` (`src/main.rs:137-140`
  es la llamada; su efecto es de GPUI, no leído aquí).
- Que Enter/Espacio abra la entrada del rail focuseada: `rail.rs` no tiene handler de teclado; la
  cabecera lo afirma (`src/rail.rs:1-3`) pero la semántica de `div` focuseable no está en el
  paquete.
- El interior de los módulos solo invocados: `look::watch/resolve/apply`, `glass::{start,poll}`,
  las vistas de página (`set_shown`, `focus_table`, `apply`, `palette_list`…), `registry`,
  `palette::Index`, `shortcut::repair/state`, `replace::replacement/replace/restore`,
  `hwinfo::read`, el dibujo de bloques de `skeleton.rs` más allá de `phase_now`, y los detalles de
  `state::parse/to_json` más allá de `load/save/fit`.
- La carrera `--after` > 5 s descrita en §7 (posible `Shown` sin ventana), y si el reinicio
  elevado (camino A, sin handle esperado) puede cerrar la ventana vieja y aun así no llegar a
  abrir la nueva.
- Coste real de `is_elevated()` en el hilo de creación (`src/app.rs:306`) y de `state::load()`
  pre-ventana (`src/main.rs:92`): el código los hace una vez; su impacto no se midió.
- Comportamiento ante pipe ocupado por una instancia de otro usuario o de otro proceso con el
  mismo SID: el SDDL y el primer-instancia lo impiden por diseño (`src/win/single.rs:79-105`), sin
  prueba viva en este estudio.
- Los tests citados (`src/args.rs:70-126`, `src/rail.rs:183-217`, `src/statusbar.rs:137-149`,
  `src/win/single.rs:204-233`, `src/elevate.rs:129-150`, `src/empty.rs:136-194`) existen como
  código; no se corrieron.
