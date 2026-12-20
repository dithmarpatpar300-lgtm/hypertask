# P5 · Services, acciones y teclado — estudio de código

Alcance: solo lectura de `src/services.rs`, `src/win/services.rs`, `src/registry.rs`,
`src/palette/**`, `src/keys.rs`, `src/win/shell.rs`, `src/shortcut.rs`, `src/startup.rs`,
`src/win/startup.rs`, `src/win/shortcut.rs` (+ los consumidores directos en `src/app.rs`,
`src/rail.rs` y `src/procs/view.rs` cuando explican precedencia o hilo). Sin compilar ni correr nada:
todo lo de tiempo de ejecución queda como «según el código», no verificado en ventana.

## 1) Propósito

La pestaña **Servicios** replica la de Task Manager: listar cada servicio Win32 con su proceso,
nombre visible, estado, tipo de arranque y grupo svchost, y poder Start/Stop/Restart y cambiar el
tipo de arranque (`src/services.rs:1-3`, `src/win/services.rs:1-3`). Alrededor hay tres piezas de
«acciones» transversales: el **registro de comandos** de la ventana (`registry.rs`), la **paleta
Ctrl+K** que busca en memoria (`palette/`), y el **mapa de teclado** (`keys.rs` + bindings por
página). Debajo, `win/shell.rs` pone las llamadas al shell (Explorer, Bing, services.msc) y
`win/shortcut.rs` el atajo global Ctrl+Alt+tecla vía `.lnk` del Start Menu. Por último, la pestaña
**Startup** (`startup.rs` + `win/startup.rs`) lista lo que Windows arranca al iniciar sesión
delegando en la crate externa `rf-startup`.

## 2) Componentes

| Archivo | Qué es | Líneas clave |
|---|---|---|
| `src/services.rs` | Vista/pestaña Servicios: tabla, búsqueda, orden, menú contextual, botones, loop de refresco 3 s, estados vacío/lento/fallido compartidos con otras páginas | `COLUMNS` 53-60; loop 282-371; `run` 486-508; `set_start` 512-543; render 616-737 |
| `src/win/services.rs` | SCM de Windows: enumerar, grupo/tipo de arranque (con caché), Start/Stop/Restart, cambio de tipo de arranque | `list` 163-215; `group_of` 229-246; `control` 278-297; `set_start_type` 250-262 |
| `src/registry.rs` | Las acciones de la **ventana** como datos: título dinámico, atajo, disponibilidad según contexto, alias para la paleta | `Command` 10-22; `all` 34-46; `available` 80-88 |
| `src/palette/search.rs` | El «pensamiento» de la paleta: índice en memoria (comandos/procesos/servicios), fuzzy, ranking, acciones por Tab | `fuzzy` 233-272; `search` 184-208; `actions` 94-122 |
| `src/palette/mod.rs` | La paleta dibujada: caja, lista (máx. 12), ↑/↓/Enter/Esc/Tab, fade de apertura/cierre | bindings 36-47; `tab` 147-161; `escape` 163-170 |
| `src/keys.rs` | Capa de teclado global como decisiones puras y testeables: tabla de bindings, escalera de Esc, pausa al mantener Ctrl | `TABLE` 33-49; `escape_step` 108-120; `HoldPause` 149-196 |
| `src/win/shell.rs` | Explorer (revelar/propiedades), Bing, services.msc; también elevación y abrir el Task Manager real | `reveal` 19-25; `search_online` 28-34; `properties` 52-63; `open_services_console` 66-70 |
| `src/shortcut.rs` | Diálogo que graba la combinación Ctrl+Alt+tecla, avisa si está tomada y guarda/quita vía `win::shortcut` | `key_down` 35-64; `change` 68-95 |
| `src/win/shortcut.rs` | El `.lnk` en Start Menu que lleva la tecla: crear, leer, reparar tras mover de carpeta, quitar, sondear si otra app la tiene | `set` 191-200; `repair` 220-232; `taken_elsewhere` 236-246 |
| `src/startup.rs` | Vista Startup: columnas, chips Todo/Usuario/Equipo/Carpetas, búsqueda, activar/desactivar, revelar, buscar online | columnas 49-55; `reload` 377-416; `switch` 454-473 |
| `src/win/startup.rs` | Implementación Windows de los traits de `rf-startup` (registro, carpetas, .lnk, procesos, disco/red, entorno) y la escritura `StartupApproved` | `list` 49-58; `set_enabled` 366-380; `write_binary` 382-413 |
| `Cargo.toml:25` | `rf-startup` es dependencia git externa fijada a un rev (`c9cc4c8…`): el modelo, la recolección y `approved::encode` viven fuera de este repo | 25 |

## 3) Servicios

### 3.1 Enumeración: cada 3 s, solo con la pestaña visible

- El loop vive en `ServicesView::new` y se lanza desacoplado (`src/services.rs:282-371`). Cada vuelta
  pregunta si `shown` es verdadero; si la pestaña está oculta, el trabajo es `None` y **no se lee
  nada** (`src/services.rs:286-290`, comentario en 222-223: «a hidden tab costs nothing»).
- La lectura va a un hilo propio con `crate::blocking::run("hypertask-services", …)` llamando a
  `win::services::list` (`src/services.rs:291-294`) — nunca en el hilo de la ventana (regla §5.1 del AGENTS).
- Entre lecturas se espera `REFRESH = 3 s` (`src/services.rs:35`), seleccionando contra el canal de
  «reintentar ahora» (`src/services.rs:357-368`). `set_shown(true)` envía ese reintento al instante,
  para no esperar el resto de la pausa al abrir la pestaña (`src/services.rs:424-435`); lo llama
  `app.rs` al crear la vista y en cada `open()` (`src/app.rs:313`, `src/app.rs:704`).
- `win::services::list` (`src/win/services.rs:163-215`) abre el SCM con
  `SC_MANAGER_CONNECT | SC_MANAGER_ENUMERATE_SERVICE` (sin admin) y enumera con **una**
  `EnumServicesStatusExW` en modo `SC_ENUM_PROCESS_INFO`, tipo `SERVICE_WIN32`, estado
  `SERVICE_STATE_ALL`; buffer inicial de 64 KiB que crece con `ERROR_MORE_DATA` y handle de
  reanudación (`src/win/services.rs:164-213`). De cada servicio salen nombre de clave, nombre visible,
  PID (`None` si `dwProcessId == 0`) y estado mapeado (`src/win/services.rs:192-204`, `state_of`
  126-134: cualquier estado no reconocido cae a `Stopped`).
- Solo servicios Win32: los de driver no aparecen (el tipo es `SERVICE_WIN32`, línea 174).

### 3.2 Columnas, búsqueda y orden

Seis columnas (`src/services.rs:53-60`): Nombre 200 px, PID 80 (alineado a la derecha, 158-160),
Descripción (nombre visible) 360, Estado 110, Tipo de arranque 110, Grupo 160. Las celdas salen de
`render_td` (`src/services.rs:179-197`): un servicio `Stopped` se pinta apagado (terciario) para que
resalten los que corren (comentario 188); PID, tipo de arranque y grupo vacíos se muestran en blanco
mientras la segunda fase (grupo/start) no llegó.

- **Búsqueda** (luego de trim y minúsculas, `src/services.rs:261-266`): coincide si el **nombre** o el
  **nombre visible** contienen el texto, o si el **PID empieza** por el texto (`starts_with`, no
  contiene) (`src/services.rs:92-104`).
- **Orden**: por defecto Nombre ascendente (`src/services.rs:249`, marca `ascending` en 161-163);
  `perform_sort` mapea Descendente/Ascendente/Default→Nombre asc (`src/services.rs:167-177`).
  Empates siempre resueltos por nombre en minúsculas (`src/services.rs:106-118`). El orden enum hace
  que ascendente por Estado ponga primero `Running` y último `Stopped`
  (`src/win/services.rs:23-30`; test en `src/services.rs:774-780`), y por tipo de arranque
  `Automatic < Manual < Disabled < Other` (`src/win/services.rs:47-53`).
- La selección se guarda **por nombre de servicio** y sobrevive al refresco sin scroll
  (`src/services.rs:67-68`, `sync_selection` 128-144).

### 3.3 Grupo svchost: de dónde sale (segunda fase, con caché)

La enumeración **no** trae grupo ni tipo de arranque: `list` solo lee la caché en memoria
(`src/win/services.rs:196-204`). Después de mostrar las filas, la vista pide los nombres que faltan
(`GroupCache::missing`, `src/services.rs:313-314`) y los resuelve en otro hilo
(`hypertask-service-groups`, `src/services.rs:333-338`) para luego parchear filas y caché
(`src/services.rs:339-355`). El motivo está escrito: abrir ~300 servicios cada pocos segundos costaba
más que la lista misma (`src/win/services.rs:136-137`, `160-162`).

`group_of` (`src/win/services.rs:229-246`) usa `QueryServiceConfigW` y de ahí:

1. El grupo svchost se saca del **camino binario**: `svchost_group` busca el token `-k` (sin importar
   mayúsculas) y toma el siguiente (`src/win/services.rs:264-269`): `"netsvcs"` de
   `svchost.exe -k netsvcs -p`.
2. Si no hay `-k`, cae al **grupo de orden de carga** (`lpLoadOrderGroup`) recortado, si no está vacío
   (`src/win/services.rs:241-244`).
3. El tipo de arranque viene del mismo `QueryServiceConfigW` (`dwStartType` → `StartType::from_raw`,
   `src/win/services.rs:55-63`, `245`).

La caché `GroupCache` guarda `Option<Config>` por nombre (`src/win/services.rs:138-158`): un servicio
que no se pudo abrir queda como «leído pero sin config» y **no se reintenta** mientras siga en la
lista (detalle en §10). `resolve_groups` también olvida los servicios desaparecidos para que la
caché no crezca (`src/win/services.rs:217-227`, nombres vivos en `src/services.rs:316-317`).

### 3.4 Start / Stop / Restart y tipo de arranque

- Acciones de GPUI declaradas en `src/services.rs:28`
  (`StartService, StopService, RestartService, OpenServices, SearchService, StartAutomatic,
  StartManual, StartDisabled`). Habilitación en el menú contextual: Start solo si `Stopped`;
  Stop/Restart solo si `Running`; los tres «fijar tipo de arranque» deshabilitados si el tipo aún es
  desconocido (`start` es `None`) o ya es ese (`src/services.rs:204-210`). Los botones de la cabecera
  repiten la misma regla (`src/services.rs:710-733`).
- Ejecución: `run()` toma el servicio seleccionado **por nombre** y lanza
  `blocking::run("hypertask-service", … win::services::control)` (`src/services.rs:486-491`). Al
  terminar, si hubo error muestra notificación con `service_failed(display, error)` y, si fue
  `AccessDenied` y la app **no** está elevada, agrega el consejo de reiniciar como administrador
  (`src/services.rs:493-501`). Si tuvo éxito no hay toast: solo `cx.notify()` y el nuevo estado se ve
  en el siguiente refresco de ≤3 s (`src/services.rs:502-504`). Si el hilo no llegó a arrancar
  (`job.await` es `None`) se sale en silencio (`src/services.rs:492`).
- `control` (`src/win/services.rs:278-297`) abre el SCM con `SC_MANAGER_CONNECT` y el servicio con
  `SERVICE_START | SERVICE_STOP | SERVICE_QUERY_STATUS` (línea 280). Start = `StartServiceW`,
  Stop = `ControlService(SERVICE_CONTROL_STOP)` (299-306). **Restart**: para, luego sondea el estado
  cada 250 ms hasta 30 s esperando `Stopped`; si no para, error `service_did_not_stop`; recién ahí
  arranca (`src/win/services.rs:284-295`).
- **Errores**: `ServiceError` tiene dos variantes (`src/win/services.rs:83-96`): `AccessDenied` (cuando
  el código es `ERROR_ACCESS_DENIED`, 98-106) y `Other(mensaje de Windows)`. Ojo: el texto de
  `AccessDenied` reutiliza `text::kill_access_denied()` (`src/win/services.rs:92`), el mismo texto que
  el de terminar procesos. No hay confirmación previa para Stop/Restart ni para cambiar el tipo de
  arranque en esta pestaña.
- **Cambiar tipo de arranque**: `set_start_type` (`src/win/services.rs:250-262`) usa
  `ChangeServiceConfigW` con `SERVICE_NO_CHANGE` (`u32::MAX`) en todos los campos menos el tipo de
  arranque; `StartType::Other` nunca se escribe y devuelve un error con texto fijo en inglés sin pasar
  por i18n (`src/win/services.rs:65-73`, `251-253`). La vista lo corre en
  `blocking::run("hypertask-service-config", …)` y, si sale bien, actualiza al instante la caché y la
  fila (`src/services.rs:512-543`, `GroupCache::set_start` en `src/win/services.rs:152-157`).

### 3.5 Abrir services.msc

Tres caminos, todos al mismo sitio: botón de cabecera (`src/services.rs:703-709`), menú contextual
(`OpenServices`, `src/services.rs:212`), y el comando de la paleta/registro
(`Command::OpenServicesConsole`, ejecutado en `src/app.rs:841-843`). La vista lo lanza con
`drop(blocking::run("hypertask-services-msc", shell::open_services_console))`
(`src/services.rs:605-607`), y el shell hace `ShellExecuteW("open", "services.msc")`
(`src/win/shell.rs:65-70`). Sin espera ni manejo de error visible.

### 3.6 Estados vacío / lento / fallido (8 s)

La constante de la página es `READ_TIMEOUT = 8 s` (`src/services.rs:38`), distinta del umbral de
«stall» de 10 s del layout compartido (§10). Mecanismo (`src/services.rs:295-325`):

- Si la lectura no responde en 8 s, la página declara `services_slow` pero **sigue esperando la misma
  lectura** hasta que conteste: un cuelgue nunca se suma a otro (`src/services.rs:297-305`).
- Si la lectura responde con error: se loguea `warn` y se muestra `services_unreadable(error)`
  (`src/services.rs:320-323`). Si el hilo ni siquiera arrancó: `services_unreadable(not_answered_yet)`
  (`src/services.rs:324`).
- `fail()` solo cambia `error` y notifica: **la lista anterior se conserva** (`src/services.rs:442-448`).
- El dibujo lo decide `empty::layout`: si ya cargó una vez, las filas mandan y el error va en una
  franja superior con botón «Reintentar» (`src/empty.rs:63-69`, `src/services.rs:651-655`); antes de la
  primera carga, error ⇒ cuerpo completo «Failed» (`src/empty.rs:71-72`), y sin error: nada hasta
  150 ms, esqueleto de 14 filas hasta 10 s, luego «Stalled» (`src/empty.rs:17-20`, `73-76`;
  `src/services.rs:657-659`). Con búsqueda sin resultados: «NoMatch» con botón para limpiar
  (`src/services.rs:660-673`); lista vacía real: `no_services` sin acción (`src/services.rs:674`).
  El botón Reintentar pide una lectura inmediata por el canal `retry` (`src/services.rs:450-454`).

## 4) Registro de acciones (`registry.rs`)

Es la lista única de **qué hace cada acción de la ventana**, separada de cómo se ejecuta
(`src/registry.rs:1-3`). Cada `Command` (`src/registry.rs:10-22`) es una página o uno de seis toggles:
`TogglePause`, `ToggleRail`, `ToggleDetails`, `FocusSearch`, `RunAsAdmin`, `OpenServicesConsole`.
`all()` los ordena: primero las páginas en orden del riel (`Page::ALL`), después los toggles en ese
orden fijo (`src/registry.rs:34-46`).

Tres datos por comando, todos derivados del `Context` (`page, paused, rail_collapsed, details_open,
elevated`, `src/registry.rs:24-32`):

- **`title()`** (`src/registry.rs:53-67`): los toggles nombran lo que harán («Pausar» / «Reanudar»,
  «Mostrar detalles» / «Ocultar detalles» según el estado actual).
- **`shortcut()`** (`src/registry.rs:69-78`): Ctrl+N para páginas (posición en el riel vía
  `page_shortcut`, 48-51), «mantener Ctrl» para la pausa, `Enter` para detalles, `Ctrl+F` para buscar;
  `ToggleRail`, `OpenServicesConsole` y `RunAsAdmin` no tienen tecla (`None`).
- **`available()`** (`src/registry.rs:80-88`): lo que no haría nada no se ofrece — `ToggleDetails`
  solo en Processes; `FocusSearch` solo en Processes/Services/Startup/Connections; `RunAsAdmin` solo
  si no está elevada.
- **`aliases()`** (`src/registry.rs:90-101`): palabras extra que encuentran el comando en la paleta
  («freeze hold stop resume», «elevate uac», «services.msc console»…).

**Quién lo consume**, dos sitios:

1. **La paleta**: `toggle_palette` en `src/app.rs:761-765` filtra `registry::all()` por
   `available(&ctx)` y pasa `(comando, título, atajo)` al índice; la paleta muestra el atajo como
   detalle de la fila (`src/palette/search.rs:139-150`). Al elegir, `run_command`
   (`src/app.rs:827-845`) ejecuta: página → `open`, pausa → `set_frozen(!frozen)` (ojo: es el *freeze*
   completo, no la pausa por Ctrl), detalles → abre/cierra el inspector, buscar → `focus_search`,
   admin → `relaunch_elevated`, servicios → el mismo `blocking::run` de services.msc.
2. **Los tooltips del riel**: `src/rail.rs:93-96` compone «Etiqueta (Ctrl+N)» con `page_shortcut`, así
   la tecla que se ve es la que funciona (mismo principio declarado en `src/registry.rs:1-3`).

Nota de alcance: el registro **no** incluye las acciones de página (Start/Stop de un proceso o
servicio); esas viven escritas a mano en `palette/search.rs` (§5). El comentario de cabecera dice «una
página posterior agrega sus comandos aquí y la paleta los tendrá» (`src/registry.rs:3`): según el
código actual, eso todavía no ocurre.

## 5) Paleta Ctrl+K

### 5.1 Qué busca y con qué datos

Solo memoria, nunca espera al sistema (`src/palette/mod.rs:4-5`, `src/palette/search.rs:1-4`). Al
abrirse, `app.rs` construye el índice con tres fuentes (`src/app.rs:761-765`): los comandos del
registro disponibles ahora, los procesos del **último snapshot** (`self.last`), y los servicios de la
**última lectura de Servicios** vía `palette_list` (`src/services.rs:391-401`). Consecuencia directa
del código: si la pestaña Servicios nunca se abrió, la paleta no devuelve servicios (la lista solo se
lee con la pestaña visible, §3.1).

Cada entrada guarda campos en minúsculas contra los que se compara (`src/palette/search.rs:28-43`):
comandos → título + alias; procesos → nombre de archivo + descripción del programa («Google Chrome»
encuentra `chrome.exe`, 151-156); servicios → nombre visible + nombre de clave (168-178). El detalle
gris es la tecla (comando), el PID (proceso) o el nombre de clave (servicio).

### 5.2 Ranking: prefijo > palabra > substring > subsecuencia; PID exacto

`fuzzy` (`src/palette/search.rs:233-272`) puntúa un campo:

| Tipo de coincidencia | Puntaje |
|---|---|
| Exacta (todo el campo) | 1000 |
| Prefijo (empieza en 0) | 800 − holgura |
| Inicio de palabra (substring precedida de no alfanumérico) | 600 − holgura − posición (tope 50) |
| Substring dentro de una palabra | 400 − holgura − posición (tope 50) |
| Subsecuencia (letras en orden, con huecos) | base 100, +8 por letra consecutiva, +6 por inicio de palabra, −hueco (tope 20 por hueco), recortado a 1..299 |

La «holgura» es `min(len(campo) − len(query), 100)`: cuanto más corto el campo, mejor puntaje
(`src/palette/search.rs:241-252`). El puntaje de la entrada es el mejor de sus campos, combinado con
el PID: si la query es solo dígitos, PID exacto = **900**, prefijo de PID = 450 (`src/palette/search.rs:211-228`).

Orden final (`src/palette/search.rs:192-197`): puntaje descendente; a igualdad, por tipo
(`Command < Process < Service`, 19-25); luego por «peso» descendente (solo procesos: su CPU,
`weight = p.cpu`, línea 164); luego título alfabético. Después hay topes por tipo:
8 comandos, 8 procesos, 6 servicios (`src/palette/search.rs:125-128`, `198-207`), y la UI muestra las
primeras 12 filas (`src/palette/mod.rs:24-25`, `115-121`). Sin nada escrito, la búsqueda devuelve
**solo comandos** (hasta 16, `src/palette/search.rs:183-188`).

### 5.3 Acciones con Tab

Enter (o clic) ejecuta la acción por defecto: ir a la página, **mostrar** el proceso
(`ProcAction::Show`) o **mostrar** el servicio (`Show`) (`src/palette/search.rs:82-90`). Tab abre el
submenú de acciones del resultado (`src/palette/mod.rs:147-161`); Esc vuelve a la lista y el segundo
Esc cierra la paleta (`src/palette/mod.rs:163-170`).

- **Proceso** (`src/palette/search.rs:97-107`): Mostrar, Terminar, Terminar árbol, Abrir ubicación,
  Modo eficiencia, Buscar online. Todas viajan con la `ProcKey` (PID **y** hora de inicio, 3-4): si el
  proceso terminó o el PID ya es otro proceso, `app.rs` muestra «ya terminó» y no actúa
  (`src/app.rs:793-800`). Terminar/terminar árbol pasan por `confirm_end` (diálogo de confirmación de
  la página Processes, `src/app.rs:801-808`).
- **Servicio** (`src/palette/search.rs:108-122`): siempre «Mostrar en Servicios»; Start solo si está
  `Stopped`; Stop y Restart solo si está `Running`; en `Starting/Stopping/Paused` solo queda Mostrar.
  Al ejecutar abre Servicios, revela el servicio por nombre y, si ya no está, avisa «ya no está en la
  lista» (`src/app.rs:810-823`).
- **Comando**: sin acciones Tab (lista vacía, `src/palette/search.rs:96`).

### 5.4 Qué NO incluye aún (según el código)

El enum de destinos tiene exactamente tres variantes (`src/palette/search.rs:11-17`): `Command`,
`Process`, `Service`. Por tanto la paleta **no** busca: entradas de **Startup**, conexiones,
dispositivos/paneles de Performance, sensores, opciones de tema/idioma/ajustes, archivos o carpetas,
ni ventanas abiertas. Tampoco incluye dos acciones que sí existen en las páginas: **Propiedades** del
proceso (no está en `ProcAction`, `src/palette/search.rs:53-63`) y **cambiar el tipo de arranque** de
un servicio (no está en `ServiceAction`, 65-72). Y por construcción, servicios solo si la pestaña
Servicios se abrió al menos una vez (§5.1), y procesos solo los del último snapshot.

## 6) Teclado global de la app

### 6.1 Mapa completo de atajos de ventana

Una sola tabla (`src/keys.rs:33-49`) registrada al arrancar (`src/main.rs:76-83` registra, en orden,
`keys`, `procs::view`, `services`, `startup`, `connections`, `perf` y por último `palette`):

| Tecla | Acción | Contexto / nota |
|---|---|---|
| Ctrl+1 … Ctrl+9 | Ir a la página N del riel | Sin contexto (ventana). Hay 6 páginas (`src/app.rs:59-66`), así que Ctrl+7/8/9 no hacen nada: `page_for_digit` devuelve `None` (`src/keys.rs:51-55`) |
| Ctrl+Tab / Ctrl+Shift+Tab | Página siguiente / anterior, con vuelta al inicio | `cycle` envuelve (`src/keys.rs:57-62`) |
| Ctrl+F | Foco a la búsqueda de la página | Sin contexto; en Performance/Sensors no hace nada (`src/app.rs:725-734`) |
| Ctrl+K | Abrir/cerrar la paleta | `toggle_palette` (`src/app.rs:754-760`) |
| `/` | Foco a la búsqueda | Solo `TaskManager && !Input`: dentro de un campo de texto es una letra (`src/keys.rs:47-48`) |

Handlers en la raíz: `src/app.rs:1417-1435` (GoPage1..9 → `go_digit`, Next/Prev con `cycle`,
FocusSearch, OpenPalette). Al cambiar de página, `open()` da el foco a la tabla de la página para que
sus teclas (Delete, Esc, flechas) actúen desde la primera pulsación (`src/app.rs:691-708`).

### 6.2 Teclas de página (fuera de la tabla global)

Processes (`src/procs/view.rs:62-74`): **Delete** = terminar tarea, además Ctrl+A (seleccionar todo),
Shift+↑/↓ (extender selección), Enter (abrir inspector), Ctrl+C (copiar nombre), Ctrl+Shift+C (copiar
detalles) — todas bajo el contexto `Processes && !Input` (`src/procs/view.rs:58-60`), para que dentro
de un texto borren/seleccionen texto. **Delete solo existe en Processes**: ni Servicios ni Startup
bindean Delete (solo bindean Escape, `src/services.rs:32-34`, `src/startup.rs:30-32`).

### 6.3 Esc por capas (precedencia)

`escape_step` (`src/keys.rs:108-120`) quita **una** capa por pulsación, de adentro hacia afuera:
1) texto de búsqueda → 2) foco en la caja de búsqueda → 3) selección → 4) panel abierto → nada.
Cada página arma sus `Layers` y ejecuta el paso: Processes pasa `panel_open = drawer.open` y
`ClosePanel` cierra el inspector (`src/procs/view.rs:308-330`); Services y Startup pasan
`panel_open: false` siempre (`src/services.rs:582-603`, `src/startup.rs:507-527`), así que su cuarta
capa es inalcanzable. Performance no usa la escalera: su Esc es `Collapse` en contexto propio
(`src/perf.rs:23-29`). La paleta tiene su propia precedencia: bindings en el contexto del campo
(`Palette > Input`, mismo nivel que los del campo pero registrados después, por eso ganan;
`src/palette/mod.rs:31-47`) y Esc con dos niveles — de las acciones Tab vuelve a la lista; si no, cierra
(`src/palette/mod.rs:163-170`). Un Esc con la paleta abierta nunca llega a la página de atrás porque
el contexto del campo está más profundo en la pila de focos (test en `src/palette/mod.rs:322-335`).

### 6.4 Pausa al mantener Ctrl (y su precedencia frente a atajos)

Mantener Ctrl **300 ms** sin pulsar otra tecla pausa los números; soltarlo reanuda
(`src/keys.rs:122-124`, `137-138`). La lógica es una máquina de estados pura (`HoldPause`,
`src/keys.rs:149-196`): Ctrl baja → `Wait` (arma un temporizador); cualquier tecla pulsada con Ctrl
vía `observe_keystrokes` cancela la espera — un atajo rápido (Ctrl+1, Ctrl+F) **no** congela ni un
instante (122-124, `src/app.rs:456-457`); vencidos los 300 ms sin más teclas, `due()` pausa.
Detalles de precedencia:

- Un segundo «Ctrl baja» (p. ej. entra Shift con Ctrl ya apretado) no reinicia la espera
  (`src/keys.rs:144-154`).
- Soltar Ctrl solo reanuda si la pausa vino del *hold*; nunca descongela un «Freeze all»
  (`src/app.rs:586-588`). El freeze es el toggle persistente de la paleta/barra
  (`set_frozen`, `src/app.rs:546-554`), capa superior a la pausa temporal.
- Si la ventana pierde el foco con Ctrl apretado (el «soltar» nunca se ve), `lost_focus()` reanuda al
  perder activación, salvo que haya freeze (`src/app.rs:450-455`, `src/keys.rs:189-195`).
- El temporizador corre en fondo con `HOLD + 10 ms` de margen (`src/app.rs:571-585`), disparado desde
  `on_modifiers_changed` en la raíz (`src/app.rs:1436-1438`).

## 7) Shell: ubicación, propiedades, búsqueda online

Todo en `src/win/shell.rs`. Los llamadores envuelven en `crate::blocking::run` y sueltan el resultado
(`drop(…)`) en todos los casos: fire-and-forget, sin toast de error.

- **Abrir ubicación** (`reveal`, `src/win/shell.rs:19-25`): `explorer.exe /select,"<ruta>"` vía
  `Command::new("explorer.exe").raw_arg(…).spawn()`. El comentario asume que las rutas de Windows no
  pueden contener `"` (línea 20). Llamadores: Processes (`src/procs/view.rs:1009`) y Startup
  (`src/startup.rs:483-490`, solo si `program` no está vacío).
- **Propiedades** (`properties`, `src/win/shell.rs:52-63`): `SHObjectProperties(SHOP_FILEPATH)`, con
  COM inicializado en el hilo que llama; la hoja corre en un hilo del propio shell, este hilo solo la
  pide (50-51). Único llamador: Processes, en `blocking::run("hypertask-properties", …)`
  (`src/procs/view.rs:770-778`), y el menú solo lo ofrece si la fila tiene ejecutable
  (`src/procs/table.rs:862`). Ni Servicios ni Startup ofrecen Propiedades.
- **Buscar online** (`search_online`, `src/win/shell.rs:28-34`): construye
  `https://www.bing.com/search?q=<query>` con `encode_query` (alfanuméricos y `-._~` quedan, espacio
  es `+`, el resto %XX sobre UTF-8, 36-48) y lo abre con `ShellExecuteW("open")` en el navegador por
  defecto. Llamadores con su query: proceso = nombre + descripción, servicio = nombre + nombre visible
  (`src/services.rs:609-613`), entrada de arranque = nombre + editor (`src/startup.rs:492-496`).
  Sin confirmación antes de salir a Bing.

## 8) Shortcut de arranque rápido (Ctrl+Alt+tecla)

Mecanismo: Explorer escucha las teclas de los accesos directos del Start Menu y arranca el programa;
HyperTask no corre nada en segundo plano. Si ya está abierto, la nueva instancia cede el paso a la
ventana existente (`src/win/shortcut.rs:1-4`). Windows solo acepta Ctrl+Alt (+Shift opcional).

- **Qué combinaciones valen**: `Hotkey::from_keys` exige Ctrl **y** Alt, **sin** tecla Windows, y una
  tecla letra/dígito/F1–F12 (`src/win/shortcut.rs:44-52`, `77-90`); Shift es opcional pero queda
  registrado en la palabra (`to_word`, 54-58: VK en byte bajo, modificadores HOTKEYF_* en el alto).
  El diálogo descarta modificadores solos, Esc, Tab y Enter antes de interpretar la pulsación
  (`src/shortcut.rs:35-40`) e ignora combinaciones inválidas con la nota «necesita Ctrl+Alt»
  (`src/shortcut.rs:61`). Ojo: la palanca de captura del diálogo **no** excluye Ctrl+K/Ctrl+F etc. más
  allá de exigir Ctrl+Alt; esas combinaciones globales de app usan Ctrl solo, así que no chocan.
- **Sonda de «otra app la tiene»**: al elegir una tecla válida, el diálogo pregunta en segundo plano
  (`hypertask-hotkey-probe`) si otra app global la tiene, probando con `RegisterHotKey` momentáneo +
  `MOD_NOREPEAT` y soltando enseguida (`src/shortcut.rs:47-59`, `src/win/shortcut.rs:234-246`). La nota
  solo aparece si la tecla elegida sigue siendo la misma al responder. Límite declarado: la sonda
  **no ve** las teclas que usan otros accesos del Start Menu, porque Explorer las guarda él
  (`src/win/shortcut.rs:234-235`).
- **Creación** (`set`, `src/win/shortcut.rs:191-200`): destino
  `%Programs%/HyperTask.lnk` (`FOLDERID_Programs`, 132-140). Si ya existe un `.lnk`, se lee su destino
  y se exige que sea «nuestro» (ver guarda abajo); si no, error y no se pisa nada. Escribe target =
  `current_exe`, carpeta de trabajo = carpeta del exe, icono = el exe, descripción localizada y la
  palabra de tecla, guarda con `IPersistFile::Save` y avisa a Explorer con `SHChangeNotify`
  (`write_link`, `src/win/shortcut.rs:161-178`). Corre fuera del hilo UI desde el diálogo
  (`src/shortcut.rs:68-95`); en éxito actualiza el estado de la ventana y cierra el diálogo; en error
  la nota queda en el diálogo.
- **Guarda «nuestro»**: `is_ours` compara solo el **nombre del archivo destino** con
  `hypertask.exe`, sin importar mayúsculas ni carpeta (`src/win/shortcut.rs:142-146`). Así un `.lnk`
  de otra app jamás se reemplaza ni se quita (`State::Other`, 100-109; `set` y `remove` lo garantizan
  con `anyhow::ensure!`, 197 y 210), y un `.lnk` nuestro sigue siéndolo tras moverse de carpeta
  versionada (289-291 en tests).
- **Estado** (`state`, `src/win/shortcut.rs:180-189`): `None` si no hay archivo; `Ours(tecla)` si pide a
  HyperTask — la tecla solo si la palabra guardada tiene Ctrl+Alt **y** una tecla conocida
  (`from_word`, 60-68), si no `Ours(None)`; `Other` si apunta a otro programa. La app lo lee al
  arrancar en segundo plano (`src/app.rs:326-339`).
- **Actualización tras mover de carpeta** (`repair`, `src/win/shortcut.rs:220-232`): al arrancar, si el
  `.lnk` es nuestro pero su destino **ya no existe** (p. ej. el instalador movió el add-on a una carpeta
  de versión nueva), se reescribe hacia el exe actual **conservando la tecla**. Si el destino viejo
  todavía existe, no se toca nada — para que una segunda copia (build de prueba) nunca le robe el
  acceso a la principal (217-219). Lo llama el arranque de la app con `log::warn` si falla
  (`src/app.rs:326-331`). Nota: el guardado manual (`set`) sí puede repuntar un `.lnk` cuyo destino aún
  existe: solo exige que el nombre sea `hypertask.exe`.
- **Remove** (`src/win/shortcut.rs:202-215`): si no hay archivo, éxito silencioso; si es nuestro, borra
  el archivo y notifica `SHCNE_DELETE` a Explorer; si apunta a otro programa, error y no borra. El
  diálogo solo muestra el botón Quitar si hay tecla guardada (`src/shortcut.rs:140-148`).

## 9) Startup (`src/startup.rs` + `src/win/startup.rs`): construido y pendiente

### Construido (página completa, sin stubs)

La página ya es funcional de punta a punta; no hay `TODO`/`FIXME` en ninguno de los dos archivos:

- **Lista**: columnas Nombre/Editor(Ubicación)/Ubicación/Estado/Comando (`src/startup.rs:49-55`),
  chips Todo/Usuario/Equipo/Carpetas que filtran por `SourceKind`/`is_machine_wide`
  (`src/startup.rs:57-95`), búsqueda por nombre/editor/comando (163-168), orden con desempate por
  nombre (171-184). El estado sale de la entrada de `rf-startup`: `Enabled/Disabled/Unknown`
  (`src/startup.rs:109-132`); la ubicación se nombra según el origen (carpetas, RunOnce, equipo,
  usuario) (134-143); un comando cuyo programa no está en disco se muestra con «(falta el archivo)»
  apagado (255-262).
- **Lectura**: al **abrir** la pestaña (y tras cada cambio o al reintentar), una sola lectura a la vez
  — bandera `reading` que impide solapar — en `blocking::run("hypertask-startup", …)` con el mismo
  patrón de timeout de 8 s: avisa «lento» pero sigue esperando el mismo trabajo
  (`src/startup.rs:352-363`, `377-416`). No hay refresco periódico: a diferencia de Servicios, solo
  lee al mostrarse. El editor (publisher) se lee por archivo con `company_name` en el mismo hilo
  (`src/startup.rs:383-391`, `src/win/startup.rs:415-421`).
- **Origen de datos** (`win::startup::list` → `rf_startup::collect` con `Machine`, `src/win/startup.rs:48-58`):
  registro Run/RunOnce HKCU+HKLM en vista nativa y Wow32, solo `KEY_QUERY_VALUE`, valores decodificados
  SZ/EXPAND_SZ/BINARY/DWORD con tope de 4 MiB (71-161); carpetas Startup de usuario y común por
  *known folders*, con flag de oculto (177-201); `.lnk` leídos con COM/`IShellLinkW` (ruta cruda,
  argumentos, carpeta de trabajo, show-cmd, flag run-as-admin) (205-229); procesos corriendo por
  snapshot del sistema, separando los nombres ilegibles (elevados/protegidos) para no marcarlos
  «no corriendo» (235-254); existencia de archivos con sonda de red en hilo aparte y **tope de 3 s**
  por ruta UNC/unidad remota — vencido el tope cuenta como ausente (276-317); expansión de variables
  de entorno y directorios de búsqueda System32/Windows/PATH (319-351).
- **Activar/desactivar** como Task Manager: **no borra** la entrada; escribe un valor binario bajo
  `…\StartupApproved` del hive de la propia entrada (`can_switch` = que la fuente tenga
  `approval_subkey`, `src/win/startup.rs:355-359`; `set_enabled` 366-380 con
  `rf_startup::approved::encode(activo, ahora)`). Corre en `blocking::run("hypertask-startup-switch")`,
  cualquier resultado (éxito o error) dispara una relectura, y el error va como notificación
  (`src/startup.rs:454-473`). Menú y botones se habilitan solo si `can_switch` y el estado no es ya el
  destino (`src/startup.rs:267-278`, `620-635`), igual que el menú de Servicios.

### Pendiente / límites según el código (sin marcar como TODO)

- **Lo que no se puede apagar desde aquí**: las fuentes sin `StartupApproved` (RunOnce y las claves de
  política, comentario en `src/win/startup.rs:355-356`) aparecen en la lista pero con
  activar/desactivar deshabilitados; `set_enabled` devuelve el error fijo «This entry has no on/off
  switch» en inglés sin i18n (367-372).
- **Entradas de máquina (HKLM)**: su registro de aprobación vive en HKLM (verificado 2026-12-18 según
  el comentario, `src/win/startup.rs:361-365`); sin administrador la escritura se niega y el mensaje lo
  dice (`write_binary`, 382-413, con texto fijo en inglés en 401). La UI las ofrece igual: el error
  aparece al intentar, no antes.
- **Editor en blanco**: si el programa no tiene recurso de versión o el archivo no está, el publisher
  queda vacío (`src/win/startup.rs:416-421`) — la búsqueda por editor no encuentra esas filas.
- **Revelar ubicación** deshabilitado cuando la entrada no resolvió un programa (`program` vacío,
  `src/startup.rs:276`, `485-487`).
- **Fuera de la paleta**: las entradas de arranque no son buscables con Ctrl+K (§5.4) y no existe
  comando del registro para «abrir Startup» más allá de `Command::Page(Startup)` genérico
  (`src/registry.rs:36`).
- **El modelo vive fuera**: `collect`, `Approval`, `Presence`, `Running`, `approved::encode` son de
  `rf-startup` (dep git fijada, `Cargo.toml:25`); en este repo solo están los adaptadores a Windows y
  la página. Cualquier cambio de semántica de recolección/codificación pasa por aquella crate.

## 10) Casos borde y no verificado

- **No verificado en esta sesión** (encargo de solo lectura, sin compilar): nada de lo anterior se
  ejecutó. Existen tests de unidad para fuzzy/paleta/teclado/grupo svchost/hotkey en los propios archivos pero no
  corrieron. Los tests «vivos» de servicios dependen de la máquina: enumerar >50 servicios, `EventLog`
  corriendo con PID/grupo/`Automatic` (`src/win/services.rs:327-347`), y el test de medición
  filas-vs-grupos que solo imprime tiempos (349-361). Los de denegación sin admin se saltean si la
  prueba corre elevada (363-378).
- **Grupo/start que no se reintentan**: si `group_of` no pudo abrir un servicio (o `needed == 0`), queda
  cacheado como `None` «leído» (`src/win/services.rs:219-223`, `233-235`); `missing` solo mira presencia
  de clave (142-145), así que esa fila muestra Grupo y Tipo de arranque en blanco hasta que el servicio
  desaparece de la lista. Lo mismo aplica si el SCM no abrió en `resolve_groups`: no se inserta nada y
  sí se reintenta en la siguiente pasada — asimetría a tener en cuenta.
- **`svchost_group` por tokens**: parte el camino binario por espacios y busca `-k` suelto
  (`src/win/services.rs:265-269`). Rutas entrecomilladas con espacios no rompen la búsqueda de `-k`,
  pero un `-k` dentro de una ruta entrecomillada podría dar un grupo falso; y si el exe no es svchost
  pero trae `-k`, también cuenta como grupo.
- **Estados no mapeados son `Stopped`**: `state_of` cae al caso por defecto (`src/win/services.rs:126-134`),
  así que un estado futuro o desconocido se ofrece como arrancable.
- **Restart depende de que pare**: si el servicio no llega a `Stopped` en 30 s, error y no se arranca
  (`src/win/services.rs:284-295`); Stop de un servicio con dependientes corriendo queda en el error
  crudo de Windows vía `Other` (no hay manejo de dependientes en el código).
- **8 s ≠ 10 s**: el «lento» de Servicios llega a los 8 s (`src/services.rs:38`), pero el layout pasa a
  «Stalled» a los 10 s (`src/empty.rs:20`). Antes de la primera carga, el error de los 8 s convierte el
  cuerpo en «Failed» y el Stalled de 10 s nunca se ve; ya cargada, el error es solo la franja (§3.6).
- **Enumerar con buffer cambiante**: `list` confía en que `count` describe válidamente el buffer tras
  cada llamada parcial (`src/win/services.rs:189-191`); es el punto más delicado del archivo (unsafe
  crudo sobre memoria de Windows).
- **Esc en Servicios/Startup nunca cierra «panel»**: `panel_open: false` fijo (`src/services.rs:588`,
  `src/startup.rs:513`); la cuarta capa de la escalera solo tiene efecto en Processes.
- **Paleta y procesos muertos**: un resultado ya terminado no actúa sobre un PID reutilizado porque la
  clave incluye la hora de inicio (`src/palette/search.rs:3-4`, `src/app.rs:795-800`); pero el índice
  se construye una sola vez al abrir — lo que cambió con la paleta abierta no se refleja hasta reabrir.
- **Buscar online saca datos a Bing sin avisar**: nombre+descripción del proceso o del servicio salen a
  `bing.com` con encodificación de query (sin limpiar rutas), y el resultado de `blocking::run` se
  descarta: si ShellExecute falla, el usuario no ve nada (`src/services.rs:609-613`, `src/win/shell.rs:28-34`).
- **Atajo con sonda ciega**: `taken_elsewhere` no detecta teclas usadas por otros `.lnk` del Start
  Menu (las guarda Explorer); guardar una tecla así probablemente no hace nada ni avisa más allá de no
  funcionar (`src/win/shortcut.rs:234-235`). La sonda además tiene una ventana de carrera entre
  registrar y soltar.
- **Textos fijos en inglés** fuera de i18n (contra la regla §5.5 del AGENTS): «this start type cannot
  be set» (`src/win/services.rs:252`), «This entry has no on/off switch» y «Changing a startup entry
  for every user needs administrator rights» (`src/win/startup.rs:368-401`). Sí están localizados los
  caminos principales de error vía `text::…`.
- **Startup en red**: cada sonda de ruta remota suelta un hilo que puede quedar vivo tras el tope de
  3 s si el share está muerto (`src/win/startup.rs:287-294`); con muchas entradas remotas se acumulan
  hilos hasta que Windows responde. La lectura tampoco devuelve error: `list()` no tiene variante
  fallida — si el registro no abre, simplemente no hay entradas de esa fuente
  (`src/win/startup.rs:71-88`); el timeout de 8 s de la página es la única señal visible de cuelgue.
- **Ctrl+7/8/9** están bindenados y sin página: no-op silencioso (`src/keys.rs:51-55`, `219-223`), y
  `page_shortcut` solo devuelve tecla para páginas existentes (`src/registry.rs:48-51`).
