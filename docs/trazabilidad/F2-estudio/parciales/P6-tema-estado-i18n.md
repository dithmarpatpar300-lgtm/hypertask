# P6 · Tema, estado, iconos e i18n — estudio (solo lectura)

> Alcance: `src/look/**`, `src/glass.rs`, `src/state.rs`, `src/rules.rs`, `src/icons.rs`,
> `src/win/icons.rs`, `src/text.rs`, `src/i18n.rs`, `src/i18n_en.rs`, `src/empty.rs`,
> `src/skeleton.rs`, `src/format.rs`, `src/win/{mod,appinfo,filelock,registry,replace}.rs`.
> Sin compilar ni correr cargo (encargo). Toda afirmación citada `archivo:línea`.

## 1) Propósito

P6 es la capa transversal que no lee procesos: cómo se ve la ventana siguiendo a rustyfiles
(paleta, acento, fuente, material/HyperGlass), qué recuerda HyperTask entre arranques
(`state.json` + `rules.toml`), cómo llegan los iconos sin bloquear la tabla, cómo se
traduce/formatea la interfaz y cómo se dibujan los estados vacío/carga/fallo. Debajo,
`src/win/` concentra las llamadas al sistema de appinfo/filelock/registry/replace, siempre
para correr fuera del hilo de la ventana (`src/win/mod.rs:1-2`).

## 2) Componentes

| Archivo | Rol (evidencia) |
|---|---|
| `src/look/mod.rs:1-9` | Raíz del tema: paleta light/dark/black, acento, material, carpeta de tema; `apply`/`apply_font` sobre ventana y gpui-kit (`mod.rs:24-58`) |
| `src/look/palette.rs:1-3` | Valores copiados de rustyfiles `theme.rs` @ `e011a6b3` (add-on = programa aparte, no puede enlazar sus crates); 21 campos (`palette.rs:22-45`), `light/dark/black` (`50-131`), colores de métricas fuera del tema (`170-205`) |
| `src/look/accent.rs:1-2` | Tonos del acento copiados de rustyfiles `accent.rs` @ `e011a6b3`; parseo `AccentPalette` (`21-32`), tonos propios desde un color (`44-57`), hex (`59-73`) |
| `src/look/rf_settings.rs:1-2` | Lee (nunca escribe) el `settings.toml` de rustyfiles: tema, acento, material, carpeta de tema (+ fuente, animaciones, HyperGlass, `60-78`) |
| `src/look/theme_folder.rs:1-2` | Colores de `<cfg>\themes\<nombre>\theme.toml`; sus iconos se ignoran |
| `src/look/resolve.rs:1` | Junta todo como `Palette::for_window` de rustyfiles: `Sources→Look{palette,material,metrics,glass}` (`11-28`, `61-102`) |
| `src/look/kit.rs:1-2` | Pinta los componentes stock de gpui-kit desde la misma paleta; tabla/lista transparentes para que se vea Mica/HyperGlass (`29-31`), popovers opacos a propósito (`37-41`) |
| `src/look/watch.rs:1-3` | Hilo propio que vigila settings/tema/acento cada 2 s sin tocar disco ni registro desde la UI; envía solo si cambió |
| `src/glass.rs:1-6` | Envoltura de HyperGlass (`rf_glass`) en la ventana principal; fuera de Windows todo es no-op |
| `src/state.rs:1-3` | Lo que HyperTask recuerda entre ejecuciones: un JSON chico, leído al inicio, escrito un momento después de cada cambio |
| `src/rules.rs:1-9` | Reglas por app («chrome.exe siempre en eficiencia»), persistidas por el usuario vía menú |
| `src/icons.rs:1-2` | Cola + worker de iconos; la fila dibuja placeholder hasta que llega |
| `src/win/icons.rs:25-42` | Extrae el icono propio o el de shell, solo de discos fijos locales |
| `src/text.rs` (1213 líneas) | Fachada de textos `t!()`; p. ej. pestañas `text.rs:16-26`, `fill` con placeholders `31-32` |
| `src/i18n.rs:1-7` | Motor i18n en formato rustyfiles; `src/i18n_en.rs:4` tabla inglesa `(clave, texto)` |
| `src/empty.rs:1-4` | Decisión pura `layout()` de qué mostrar sin datos, testeable sin ventana |
| `src/skeleton.rs:1-3` | Bloques grises con barrido (sheen) cada 1,4 s |
| `src/format.rs:1` | Formato de números/bytes para la UI |
| `src/win/appinfo.rs:1-3` | Nombre propio del exe (recurso de versión), ventanas conmutables, «es de Windows» |
| `src/win/filelock.rs:1-7` | «¿Quién usa este archivo?» vía Restart Manager |
| `src/win/registry.rs:1-2` | Lectura de valores sueltos de registro (solo hilos de fondo) |
| `src/win/replace.rs:1-6` | Reemplazar el Administrador de tareas vía IFEO `Debugger` |

## 3) Tema: seguir a rustyfiles

### 3.1 Fuentes y precedencia (de menor a mayor)

1. **Paleta base según `theme`.** `resolve` elige `Palette::light/dark/black` según
   `RfLook.theme`; `System` usa el modo oscuro de Windows que pasa la ventana
   (`resolve.rs:65-71`, `app.rs:593`). Valores Fluent copiados: luz `palette.rs:50-76`,
   oscuro `78-106`, negro OLED derivado del oscuro con superficies negras opacas `108-131`.
2. **Acento.** Gana el propio de rustyfiles (`accent_color`, `rf_settings.rs:157` →
   `from_color` genera 7 tonos `accent.rs:44-57`); si no, el de Windows
   (`AccentPalette`, `registry.rs:58-66` → `parse_palette`, `accent.rs:21-32`); si no,
   el default Fluent (luz `0x005FB8`, oscuro `0x60CDFF`, `palette.rs:51,79`).
   En paleta: sobre luz se usa `dark1`, sobre oscuro `light2` (`accent.rs:12-18`,
   `palette.rs:51,79`; probado en `resolve.rs:216-241`).
3. **Material/fondo.** `Solid` o **sin Mica** ⇒ opaco: color plano de ventana de Windows 11
   (`0x202020`/`0xF3F3F3`) y `window_bg.a=1` (`resolve.rs:73-77,83-86`). Tema `Black` sin
   opacidad ⇒ velo negro translúcido (0,62/0,55) sobre el fondo (`78-81`).
   Materiales: Mica/MicaAlt/Blurred(Opaque) según `backdrop` (`88-94`).
4. **Carpeta de tema (última que manda).** `apply_theme` pisa la paleta con `[dark]` o
   `[light]` según el modo (`theme_folder.rs:83-91`, llamada en `resolve.rs:82`, tras el
   paso Solid). Solo 21 claves conocidas (`theme_folder.rs:11-33` = campos de
   `palette.rs:142-167`); cada color inválido se omite con log y el resto aplica (`49-70`).
   Guarda anti-rutas: el nombre debe ser un solo componente, sin `/ \ :` ni `.`/`..`
   (reporte de un settings importado con `\\host\share`) (`theme_folder.rs:41-46`).

`--theme` **no** compite con el archivo: `main` lo parsea con `ThemePref::from_setting`
(`main.rs:57`, valores desconocidos → `System`, `rf_settings.rs:29-36`) y el watcher solo
lo usa cuando **no encuentra** `settings.toml` (`without_settings`, `watch.rs:46-51,133-136`);
en cuanto el archivo existe, él gana para siempre (`watch.rs:117-119`).

### 3.2 Watch ~2 s y archivo roto

- Hilo `hypertask-look` (`watch.rs:122-155`), `POLL = 2 s` (`17`); canal de capacidad 1 con
  `try_send`: si la UI no tomó el anterior, reintenta al round siguiente (`145-151`); solo
  envía si `Sources` cambió (`145`). La UI nunca toca disco/registro (`watch.rs:1-3`).
- Caché por **ruta + mtime**: un archivo roto se parsea (y loguea) una sola vez, no cada poll
  (`watch.rs:59-65,103-113`).
- **Ausente ≠ roto.** `pick()`: `None` (no existe) → default; `Some(Err)` (roto/ilegible) →
  **conserva lo anterior** para que la ventana no parpadee al tema por defecto
  (`watch.rs:19-28,38-42`; testeado `175-187`). Igual para settings y para `theme.toml`.
- Parseo tolerante por clave: valor desconocido en una clave cae a su default sin tirar
  todo el look (una versión más nueva de rustyfiles no rompe a HyperTask)
  (`rf_settings.rs:120-125,153,157`), salvo TOML sintácticamente roto, que sí es `Err`
  (`rf_settings.rs:272-274`) y entonces manda la regla anterior.
- `config_dir()`: `RUSTYFILES_CONFIG_DIR` si está puesto (copias de prueba), si no
  `%APPDATA%\rustyfiles` (`rf_settings.rs:165-183`).
- Fuente y tamaño también siguen a rustyfiles: fuente elegida, o Segoe UI clásíca con
  métricas Explorer, o Segoe UI Variable si está instalada (`rf_settings.rs:103-111`);
  `rem` = 16 px × percent con clamp 75–125 % (`114-117`). La fuente «Inal Sans» viene
  embebida y se registra una sola vez, solo si es la elegida (`look/mod.rs:47-80`).

### 3.3 HyperGlass (`rf-glass`)

- Es el motor propio de rustyfiles, crate externa `rf-glass` @ `c9cc4c8a…` (`Cargo.toml:32-34`);
  `glass.rs` solo lo envuelve (`attach/detach/state/set_dark/set_look/set_freezable`,
  `glass.rs:30-33`). Parámetros desde settings: frost/tint/refraction/saturation =
  `hg[0..4]`, freeze-behind = `hg_freeze_behind` (`glass.rs:61-77`; defaults
  `HG_DEFAULT=[52,50,67,62,50]`, `rf_settings.rs:80-81,140-147`). El 5.º valor (`surface`)
  no va al motor: gobierna los velos (`resolve.rs:30-43`, usado en `app.rs:595`).
- Ciclo de vida como rustyfiles: la ventana nace en **Mica**; al reportar `Running` por
  primera vez se vuelve transparente y el cristal se ve (`glass.rs:1-3`, `app.rs:653-689`);
  si `Failed`, se desacopla y queda Mica hasta que el usuario cambie el backdrop
  (`glass.rs:119-124`, `app.rs:676-679`). Polling: 50 ms mientras arranca, 500 ms en régimen
  (`app.rs:659-666`, comentario en `glass.rs:111`). Al cambiar light/dark se respeta el
  tinte con `set_dark` (`glass.rs:139-146`). Kill-switch: `RUSTYFILES_NO_BACKDROP`
  (`resolve.rs:100`). Con cristal visible: velos `glass_washes` interpolados 0→50→100
  (dark 50 ⇒ 0,18/0,22; Black multiplica el velo), sidebar/titlebar alpha 0, material
  `Transparent` (`resolve.rs:47-58`, `app.rs:595`).
- **Win10 vs Win11 — el cristal está gobernado por Mica, no al revés.** `mica_supported`
  exige build **≥ 22621** (Win11 22H2) porque el fork GPUI solo aplica backdrop desde ahí;
  por debajo sería una ventana translúcida negra (`watch.rs:53-57,125,218-225`).
  Si no hay Mica, `opaque=true` y `glass = !opaque && …` ⇒ **nunca arranca HyperGlass**
  (`resolve.rs:73,100`), tampoco Acrylic: todo cae a opaco. Ojo: el comentario de
  `resolve.rs:16` dice «desde build 22000», pero el código manda 22621 (`watch.rs:53-56`) —
  en Win11 21H2 (22000) hay Mica de sistema pero HyperTask se pinta opaco igualmente.
- En Win11 ≥ 22621 con `backdrop=glass`: `material` queda `MicaBackdrop` (lo que se ve
  mientras el motor arranca y si falla) y `glass=true` dispara el motor (`resolve.rs:89-90,100`).

## 4) Estado: `state.json` (no hay `state.toml`)

> Corrección a la premisa del encargo: el estado persistido es **JSON**. Lo que el código
> llama `state.toml` en comentarios (`rules.rs:5,145`) es texto heredado: `state.rs` solo
> produce/consume `state.json` (o `hypertask-state.json` en carpeta de prueba).

- **Qué guarda** (`state.rs:44-56`): `window` (rect + maximized, `24-31`), `page`,
  `rail_collapsed`, `view_mode`, `sort{key,desc}` (`33-38`), `inspector_open`,
  `inspector_width`, `columns` de Procesos. Mínimos 520×420, default 1100×720 (`9-13`).
- **Dónde.** `RUSTYFILES_CONFIG_DIR\hypertask-state.json` si está puesto (una copia de
  prueba nunca toca el estado real), si no `%LOCALAPPDATA%\HyperTask\state.json`
  (`state.rs:91-104`). Distinto de `config_dir()` de reglas: `HYPERTASK_CONFIG_DIR` o
  `%APPDATA%\hypertask` (`state.rs:106-117`).
- **Cuándo escribe (hilo).** Nunca en el hilo de UI: `schedule_save` arma un timer de
  600 ms (`app.rs:45,869-888`) y escribe con `blocking::run("hypertask-state", …)`
  (`app.rs:880-884`); al cerrar, un hilo `hypertask-state-exit` con espera máx. 400 ms
  (`app.rs:458-473`). Escritura atómica: tmp `*.json.tmp` + `rename` (`state.rs:124-133`).
- **Si está corrupto.** `State::parse` es por-campo: JSON inválido ⇒ todo default (no
  impide arrancar); un campo de tipo equivocado cuesta solo ese campo y el resto sobrevive;
  campos desconocidos de una versión nueva se ignoran (`state.rs:58-84,200-234`).
  `load()` ausente/ilegible ⇒ default (`120-122`).
- **Ventana fuera de pantalla.** `fit()` descarta rects no finitos o >16384 y exige que la
  barra de título pise ≥120 px × 20 px alguna pantalla actual (monitor desenchufado ⇒
  ventana recreada alcanzable); el tamaño se lleva a los mínimos (`state.rs:138-153`).

## 5) Reglas por app (`rules.toml`)

- **Formato.** TOML propio en `config_dir()\rules.toml` (`rules.rs:145-148`, carpeta en
  `state.rs:106-117`): `[[rule]] name="chrome.exe" efficiency=true priority="high"`.
  Render/parse en `rules.rs:92-105`; `efficiency` solo se escribe si es `true` y
  `priority` solo si hay valor (`68-73`); fila sin ambos campos se poda al editar
  (`76-79,135-138`). Clave = **nombre de archivo minúscula, case-insensitive**: el mismo
  nombre en dos carpetas comparte regla (`rules.rs:1-3,121-133,141-143`).
  Prioridades: idle/below_normal/normal/above_normal/high; **Real-time jamás** (necesita
  admin y puede hambrear la máquina) (`rules.rs:25-48`).
- **Lectura única al inicio, nunca vigilada.** `init()` una vez desde `main` antes de la
  ventana (`rules.rs:160-166`, `main.rs:67-68`). **Archivo roto ≠ cero reglas:** se marca
  `Broken(reason)`, no se aplica nada y **ningún guardado lo pisa** — el archivo editado a
  mano sobrevive hasta que el usuario lo arregle o borre (`rules.rs:97-99,150-156,190-205,264-270`).
  Ausente ⇒ `Ready([])`. `parse("")` vacío ⇒ sin reglas (`476-477` test).
- **Guardado.** Hilo propio `hypertask-rules`, un write a la vez con mutex (el tmp no se
  pisa entre clics), tmp `*.toml.tmp` + rename; oneshot resuelve cuando el archivo tiene
  exactamente esa lista o con el motivo (`rules.rs:239-282`). La publicación al colector
  es un **slot con la última lista** (no cola): una lista vieja en espera se reemplaza,
  nunca se aplica última (`207-237`).
- **Aplicación por el colector.** El colector corre en su hilo y por pasada: toma la lista
  si hay (`collector.rs:211-213`), `RuleBook::plan` devuelve `(ProcKey, Rule)` pendientes
  (`rules.rs:360-395`), aplica **prioridad primero y eficiencia después** (la eficiencia
  pone clase idle: va última y gana) (`collector.rs:204-232`). Refusos: reintentos en
  pasadas sucesivas ×3 y luego 1 de cada 30 (un proceso elevado/protegido cuesta un
  `OpenProcess` cada ~30 s, no cada 1 s), logueado una sola vez por regla/proceso
  (`rules.rs:284-322,383-385,408-419`; `collector.rs:233-243`). Identidad por
  `ProcKey{pid,start_time}`: un pid reutilizado es otro proceso (`rules.rs:284-286`).
  Al quitar una regla, su marca se olvida y solo se reaplica si la regla vuelve exacta
  (`rules.rs:341-358`, test `518-529`). Un colector reconstruido tras panic siembra desde
  `saved()` (última lista de la sesión), no solo desde disco (`rules.rs:176-180,212-215`,
  `collector.rs:198`).
- **Qué NO deshace al borrar.** Quitar una regla no revierte lo ya aplicado a un proceso
  en marcha: el colector solo deja de planificarla; no hay camino «restaurar prioridad» ni
  «salir de eficiencia» en `plan/set_rules` (`rules.rs:341-395`, `collector.rs:210-245`).
  La propia UI lo dice: «Removing a rule does not undo what it set on a running process»
  (`src/i18n_en.rs:218`). Incluso con la regla viva, un cambio manual del usuario sobre un
  proceso marcado-done no se pisa: `marked` sobrevive si la regla no cambió
  (`rules.rs:343-346`).

## 6) Iconos: cola/worker, caché, `RenderImage`, fallos

- **Worker único** `hypertask-icons` con COM STA en su hilo (el lookup de shell lo exige)
  (`src/icons.rs:32-52`). `IconCache::get`: si está, devuelve; si no, marca `None` en el
  mapa **antes** de encolar (se pide una sola vez) y devuelve `None` (placeholder)
  (`src/icons.rs:65-74`). El resultado vuelve por canal unbounded y la UI lo inserta con
  `insert()` (`20-26,76-78`). Tamaño pedido 32 px (16 lógicos × 200 %) (`12-13`).
- **`RenderImage`.** El worker convierte BGRA→`RgbaImage::from_raw` y crea
  `RenderImage::new(vec![Frame])` (GPUI toma píxeles BGRA en contenedor RGBA tal como los
  da `GetDIBits`) (`src/icons.rs:43-47`). `win/icons.rs` extrae con `PrivateExtractIconsW`
  y `SHGetFileInfoW`, pasa por `GetIconInfo`+`GetDIBits`, sintetiza alfa desde la máscara
  si el icono no trae canal alfa, y rechaza >256 px y monocromos (`win/icons.rs:94-190`).
- **Fallos que no rompen nada.** `icon_for`: no-local-fijo ⇒ icono genérico **sin tocar el
  archivo** (un share de red filtraría el hash NTLM y, elevado, parsearía un archivo ajeno
  con admin); borrado/ilegible ⇒ shell ⇒ genérico de extensión (`app.exe`) (`win/icons.rs:25-42,44-65`).
  Ruta ≥260 wide chars ⇒ sin icono propio (`96-99`). Si el hilo no spawnea, log y filas sin
  icono para siempre (el `known` ya quedó en `None`, `icons.rs:53-55,70-72`).

## 7) i18n

- **`t!()`** es solo un alias a `i18n::tr($s)` (`i18n.rs:135-140`); `text.rs` concentra las
  llamadas y `fill()` interpola `{nombre}` (`i18n.rs:129-133`, uso p. ej. `text.rs:31-32`).
- **IDs FNV-1a 32** sobre los bytes UTF-8 de la clave, semilla `0x811C9DC5`, primo
  `0x01000193` (`i18n.rs:111-114`; valor de control rustyfiles en test `243-247`). Los
  locales se indexan por ese id en hex (`68-81`), no por el texto de la clave.
- **`locales/_source.json`** lista cada clave con su id y su inglés (331 entradas, conteo
  local); los idiomas presentes son los archivos `ru-RU` (174 claves), `vi-VN`, `zh-Hans`,
  `zh-Hant` (125 c/u, conteo local) — el resto cae a inglés. `build.rs:40-63` embebe
  `locales/<code>.json` como `LOCALES` excluyendo `_source.json` (prefijo `_`).
- **Fallback en cadena:** idioma activo → inglés (`i18n_en::EN`, `121-127`) → la propia
  clave (`english()`, `116-119`). `en` y `tr` no tienen archivo ⇒ inglés directo
  (`i18n.rs:16-21,46-48`). Idioma al inicio: `--lang` de rustyfiles, si no el UI language
  de Windows (`26-36,83-89`); match exacto → juego de caracteres chino (TW/HK/MO/Hant ⇒
  `zh-Hant`, resto `zh-Hans`) → idioma solo (`43-66`). Algunos idiomas escriben coma
  decimal: `1,5` (`100-109`), consumido por `format.rs`.
- **El test que los cruza** (`i18n.rs:164-208`, 3 tests):
  1. `every_text_in_the_code_has_an_english_entry`: escanea `src/text.rs` buscando `t!("`
     (exige >40 hallazgos para no pasar en vacío) y exige biyección exacta contra las
     claves de `i18n_en::EN` — clave en código sin entrada inglesa, o entrada muerta, fallan
     (`164-181`). **Límite:** solo escanea `text.rs`; un `t!()` fuera de ese archivo no lo vería.
  2. `the_source_list_matches_the_english_table`: `_source.json` y `i18n_en.rs` deben tener
     igual cantidad y coincidir **en orden** clave/texto, con `id == {:08x}` del FNV
     (`183-192`). Por eso AGENTS §5.5 manda no reserializar locales: solo agregar al final.
  3. `locale_files_have_known_ids_and_the_same_placeholders`: todo id de un locale debe
     existir en `_source.json` y tener los mismos `{placeholders}` que el inglés (`194-208`).

## 8) Estados vacíos / carga / fallo

- **Función pura `empty::layout(facts)`** decide sin ventana: `Facts{loaded, waited, error,
  rows, query}` → `Body{Blank,Skeleton,Failed,Stalled,NoMatch,Empty,Data}` + `strip`
  opcional (`empty.rs:22-78`). Con datos viejos y error de fuente: los datos se siguen
  mostrando y el error va en una franja superior con Reintentar (`63-69,115-134`). Sin datos
  y error: `Failed` manda sobre cualquier espera (`71-76`, test `170-176`).
- **Tiempos.** `SKELETON_AFTER = 150 ms` (una lectura rápida jamás parpadea gris),
  `GIVE_UP_AFTER = 10 s` (pasado eso es stall: el skeleton se detiene y la página lo dice)
  (`empty.rs:15-20,73-75`). `next_change()` programa **un** redraw en cada umbral, sin
  timer perpetuo (`80-90`); `needs_frames` solo anima el skeleton con animaciones on
  (`92-95`). El barrido del skeleton dura 1,4 s lineal, fase compartida por toda la ventana
  (`skeleton.rs:13-25,34,65-89`).
- **Fallos por página (asimetría real).** Servicios sí pasa su error real a `Facts`
  (`services.rs:626`, `Failed` con motivo + retry en `658`, `Stalled` en `659`).
  Procesos y la página principal pasan `error: None` fijo (`procs/view.rs:1063`,
  `app.rs:937`): ahí `Body::Failed` es inalcanzable por esa vía — un fallo de recolección
  se ve como skeleton→stall, no como mensaje. Rendimiento usa `skeleton::plate` y
  `Stalled` sin retry (`perf.rs:373-375`).

## 9) `win/` restantes

- **`appinfo` — versión y «es de Windows».** `FileDescription`/`CompanyName` del recurso
  de versión en su primer idioma, con fallback `040904b0/e4/0000`; el puntero de
  `VerQueryValueW` se valida contra el buffer antes de leer (`appinfo.rs:27-73`).
  `window_pids()`: visibles, con título, sin owner, sin `WS_EX_TOOLWINDOW`, no cloaked
  (misma prueba que Alt+Tab) (`75-94,120-140`). `is_windows_component`: exe=None (kernel/
  servicios no legibles sin admin) ⇒ sí; si no, prefijo `%WINDIR%\` case-insensitive —
  `C:\WindowsApps\…` queda fuera a propósito (`142-153`, test `169-175`).
- **`filelock` — Restart Manager.** Sesión por grupo de 400 (`filelock.rs:34-36,213-277`):
  sesión compartida envenenaría los grupos siguientes, así que grupo rechazado se **parte
  a la mitad** y reintenta; un archivo solo que falla cuenta como `skipped`, no como
  preguntado (`223-258`). Presupuesto total **15 s** y **12 000 archivos** en carpeta
  (`30-34,134-169,174-196`); `RmGetList` con slack +8 y 4 intentos ante `ERROR_MORE_DATA`
  (`37-41,283-306`). **Jamás sigue links**: symlink/junction dentro de la carpeta se salta
  (ciclos y duplicados), aunque un link como raíz sí nombra a su carpeta destino
  (`103-127,129-133`, test `442-467`). Sin admin ve solo procesos propios/consultables:
  elevados y de otros usuarios simplemente no aparecen (`1-7`). `critical` = tipo 1000
  (`209`, pineado en test `469-484`), que la UI deja deseleccionado.
- **`registry` — y dónde viven atajos/arranque guardados.** `win/registry.rs` en sí solo
  **lee**: `AccentPalette` (HKCU), build (HKLM), strings/dwords HKLM genéricos, con patrón
  de dos llamadas y buffer truncado al tamaño real (`registry.rs:10-34,47-84`). Los atajos
  con tecla **no** son registro: es un `HyperTask.lnk` en Start menu cuyo hotkey escucha
  Explorer (nada corre en background), y el archivo es el único lugar que guarda la tecla
  (`win/shortcut.rs:1-8`, fuera del alcance P6, leídas solo cabeceras). El arranque
  on/off propio («Salesforce-style guardado») vive en `win/startup.rs` sobre los traits de
  `rf-startup` (`startup.rs:1-6`), también fuera del alcance; sí dentro de P6 está
  `replace` (abajo), que es la escritura de registro guardada del paquete.
- **`replace` — qué reemplaza y guardas.** Escribe el valor `Debugger` de IFEO para
  `taskmgr.exe` en HKLM: todo `taskmgr` (Ctrl+Shift+Esc, menú de barra, Ejecutar) abre
  HyperTask (`replace.rs:4-6,40-44`). Guardas: (a) solo se toca un valor **nuestro** —
  exe actual, cualquier ruta cuyo nombre sea `hypertask.exe` (update a carpeta versionada
  o mudanza), o destino **inexistente** (reparar un `Debugger` huérfano que rompería
  `taskmgr` en todo el sistema) (`replace.rs:14-19,137-161`); (b) un valor ajeno vivo
  (Process Explorer, un depurador) ⇒ `Other`: `replace` se niega y `restore` no borra
  (`59-65,71-75,96-103`); (c) el target se resuelve como Windows (comillas, corte en
  `.exe`, `%VAR%` expandido) antes de probar existencia, para no creer «muerto» a un
  `REG_EXPAND_SZ` ajeno y borrarlo (`163-195`, tests `354-380`); (d) la escritura exige
  elevación y ocurre en el helper elevado, nunca sin elevar (`10-13,69-70`); (e) al
  restaurar, si la clave quedó vacía se borra entera — el registro vuelve exactamente
  como estaba (`260-286`). Ruta con `"` ⇒ no se puede entrecomillar ⇒ error (`119-126`).

## 10) Formato de números/bytes (`src/format.rs`)

Unidades **binarias** (1024) para memoria/disco (`format.rs:5-7,18-29`): GB con 2 decimales,
MB con 1, KB con 0, B entero; **no hay TB** (por encima de GB, GB crece). `rate`: 0 ⇒
«0 MB/s», mínimo visible 0,1 KB/s para no redondear actividad a cero (`31-51`).
`bits` es **decimal** (10³/10⁶/10⁹ ⇒ Kbps/Mbps/Gbps) como el Administrador (`63-73`).
Separador decimal según idioma: coma ⇒ «12,3 %» con espacio, punto ⇒ «12.3%»
(`9-16,86-89`). `used_of_total` siempre en GB con 1 decimal (`53-61`); `ghz` MHz/1000 con
2 decimales (`75-78`); `uptime` `d:hh:mm:ss` (`80-84`).

## 11) Casos borde y no verificado

- **No verificado (por encargo):** nada de esto compiló ni corrió en esta pasada; los tests
  citados se leyeron, no se ejecutaron. Según AGENTS §6, «compila y los tests pasan» no
  equivale a «funciona» en ventana real: HyperGlass en Win10/Win11, el cristal real de
  `rf-glass` (crate externa, su código no está en este repo, `Cargo.toml:32-34`), y el
  Restart Manager contra procesos elevados quedan **declarados no verificados**.
- Comentario desactualizado: `resolve.rs:16` dice Mica desde build 22000; el código exige
  22621 (`watch.rs:53-57`). En Win11 21H2 la ventana sale opaca aunque el sistema tenga Mica.
- `state.toml` en comentarios de `rules.rs:5,145` no existe como archivo: el estado es
  `state.json` (`state.rs:95,99`). Quien busque un `state.toml` no lo va a encontrar.
- Iconos: si el worker no nace, el placeholder es permanente (`icons.rs:53-55`); rutas
  ≥260 caracteres pierden icono propio (`win/icons.rs:96-99`); la caché no expira nunca
  (crece con rutas distintas en la sesión, `icons.rs:22-26`).
- Reglas: archivo roto bloquea **todo** guardado hasta intervención manual
  (`rules.rs:264-267`); borrar la regla no apaga la eficiencia ya aplicada al proceso
  (`i18n_en.rs:218`). El test de i18n solo cubre `text.rs` (`i18n.rs:167`).
- `empty::layout` en Procesos/Now nunca recibe error (`procs/view.rs:1063`, `app.rs:937`):
  el cuerpo `Failed` ahí es código muerto por construcción en esta versión.
- `filelock`: una raíz que es symlink-archivo no se consulta (solo carpeta raíz enlazada
  se camina); archivos rechazados por el Manager cuentan como saltados, nunca como error
  salvo que ni la sesión arranque (`filelock.rs:129-146,171-173,246-249`).
- `replace`: un `Debugger` ajeno cuyo destino **no existe** se trata como nuestro y puede
  borrarse al restaurar — es deliberado (reparar `taskmgr` roto), pero es la única vía por
  la que HyperTask pisa un valor que no escribió (`replace.rs:143-161`).
