# F3 · Implementación tanda 2 — alineación, toggle de span y minis por núcleo (CPU)

**Orden:** segunda orden F3 (corrección del desfase reportado en ventana + toggle `1 minute | 1 hour` + mini-gráficas
por núcleo solo en el CPU expandido), en `experimental`, sin commits. **Riesgo:** medio (lógica de pantalla, sin tocar
sistema, registro, servicios ni persistencia). **Alcance respetado:** solo `src/perf.rs`, `src/app.rs`, `src/text.rs`,
`src/i18n_en.rs` y `locales/_source.json` (+ este informe y la bitácora). Sin dependencias nuevas, sin llamadas nuevas
al sistema, sin `cargo fmt`. Memory/GPU sin cambios de comportamiento (ver desviación 1).

## 1) Corrección de alineación del detalle estructurado

- `src/perf.rs:509` — `.flex_1()` en el `v_flex()` de cada columna del detalle expandido (dentro del closure `column`).
- `src/perf.rs:521` — `.items_start()` en el `h_flex` de columnas de la rama estructurada (CPU/Disk/Network).

Con esto ambas columnas arrancan en la misma línea y reparten el ancho; la columna corta ya no arranca más abajo
ni pegada a la izquierda. La rama legada de Memory/GPU (`src/perf.rs`, fila concatenada) no se tocó.

## 2) Toggle de span `1 minute | 1 hour`

**Estado en la app (`src/app.rs`):**

- `src/app.rs:234` — campo nuevo `panel_hour: bool` junto a `expanded`, con el porqué en comentario.
- `src/app.rs:521` — inicializado en `false` donde se inicializa `expanded`.
- `src/app.rs:906` — `open_device` pone `panel_hour = false` al abrir un dispositivo.
- `src/app.rs:925` — `toggle_panel` pone `panel_hour = false` en cada expand/collapse por clic.
- `src/app.rs:934` — método nuevo junto a `toggle_panel`: `set_panel_hour(hour, cx)` guarda el valor y notifica.
- `src/app.rs:1374` — la construcción de `PerfState` pasa `use_hour: self.panel_hour`.
- `src/app.rs:1375` — y `cores: &self.histories.cores` (ver §3).

**Decisión de serie (`src/perf.rs`):**

- `src/perf.rs:41` — `PerfState.use_hour: bool`.
- `src/perf.rs:304` — función pura `chart_is_hour(expanded, use_hour, hour_device, device)`:
  `expanded && use_hour && hour_device == Some(device)`.
- `src/perf.rs:326` — `panels()` la usa para decidir; si no es hora, el panel dibuja la serie del minuto de
  `Reading` (el comportamiento sin expandir).
- `src/perf.rs:338` — el campo `chart` toma `h.series` solo con `is_hour`; `src/perf.rs:343` — `seconds` (los
  segundos del tooltip) solo acompaña a la hora diezmada, como antes.
- Test nuevo `src/perf.rs:822` (`the_hour_is_drawn_only_when_open_asked_for_and_built_for_that_device`):
  hora solo con panel abierto, toggle en hora y hora de ese dispositivo; minuto en los demás casos
  (collapsed, toggle en minuto, sin hora construida, hora de otro dispositivo, y Disk con número).

**Render de las pills (`src/perf.rs:549-592`, insertadas en la cadena en `:668`, entre el encabezado y el gráfico):**

- Solo si `expanded && structured` (CPU/Disk/Network): `h_flex` con `gap_2` y dos pills.
- Estilo por pill: `rounded_full`, `px_3 py_1`, `border_1` con `pal.border`; la activa con fondo
  `pal.selection` y texto `pal.text`, la otra con texto `pal.text_tertiary` (minuto `src/perf.rs:554-570`, hora `:572-588`).
- Clic con el patrón exacto de `src/procs/strip.rs:319`: `cx.stop_propagation()` y después la acción, para que
  la pill no colapse el panel (`src/perf.rs:568` → `set_panel_hour(false, cx)`; `src/perf.rs:586` →
  `set_panel_hour(true, cx)`). Al tomar el listener no hace falta la ventana (`_window`).
- Textos nuevos: `src/text.rs:54` `one_minute()` y `src/text.rs:57` `one_hour()`, con el patrón `t!("1 minute")` /
  `t!("1 hour")` del resto de `text.rs`.
- Entradas al final de la tabla EN: `src/i18n_en.rs:336-337`.
- Entradas al final de `locales/_source.json` imitando la última (`id`, `key`, `tr`, `en`):
  `locales/_source.json:1989-1999` — `1 minute` = `983277c4`, `1 hour` = `0c43fb4a`.
  Los ids se calcularon con un bucle corto de PowerShell (FNV-1a 32 sobre UTF-8, semilla `0x811C9DC5`, primo
  `0x01000193`, máscara a 32 bits por paso) y se verificaron contra `key_id("Aranacak metin") = 29b4f21c`
  (`src/i18n.rs:246` en su test existente): el bucle devolvió exactamente `29b4f21c`, y de ahí `983277c4` / `0c43fb4a`
  (un cálculo independiente en Python dio los mismos tres valores).

## 3) Mini-gráficas por núcleo en el CPU expandido

- `src/perf.rs:43` — `PerfState.cores: &'a [crate::history::History]` (`Histories.cores` ya era ese campo público,
  `src/history.rs:101-102`); `src/app.rs:1375` lo pasa.
- `src/perf.rs:310` — helper puro `core_series(values) -> Series { max: 100.0, span: 60, bucket: 1 }`, con test en
  `src/perf.rs:833` (`a_core_series_is_one_minute_on_a_percent_scale`).
- `src/perf.rs:596` — la fila solo se construye con `expanded && device == Device::Cpu && !s.cores.is_empty()`:
  `h_flex` con `flex_wrap` y `gap_2`, insertada bajo el detalle (`src/perf.rs:671`).
- `src/perf.rs:606-613` — una celda `v_flex` por núcleo lógico, ancho fijo `w(px(110.))`, encabezado
  etiqueta + último valor (`format::percent`, o `text::NO_VALUE` si `core.last()` es `None`) y un
  `div().h(px(28.))` con `columns(Arc::new(core_series(core.last_n(60))), p.color)` — `columns` sin cache
  (`src/chart/sparkline.rs:105`), el componente barato existente; no se usa `sparkline()` aquí. La serie sale de
  `History::last_n(60)` (`src/history.rs:39-42`), solo lectura, sin llamadas al sistema.
- **Etiqueta de núcleo:** se buscó en `src/` un formato previo de «Core N» y no existe: lo único parecido es el
  struct `Core` de `src/win/hwinfo.rs:98` y la clave `t!("Cores")` de `src/text.rs`. La maqueta B de esta fase sí
  titula «Core 0», «Core 1»… (`docs/trazabilidad/F3-performance/mockups/mockup-cpu-expanded.html:47-52`). Siguiendo
  la orden, se usó el literal `format!("Core {i}")` (`src/perf.rs:609`), no una clave i18n: es el rótulo técnico
  por índice de la maqueta, y crearle una clave quedaba fuera de los archivos/textos de esta orden. Si se quiere
  internacionalizar, es una clave nueva aparte (ver desviaciones).

## 4) Tooltip: verificación sin cambio de código

**Pregunta:** si el hover calza con la línea dibujada, de dónde salen los «—», y si es defecto nuestro, de la
dependencia gpui-kit o comportamiento previo a la tanda 1. Conclusión al final; evidencia:

**Puntos asentados de la línea propia vs puntos del hover (en reposo calzan).**

- La línea se construye con la posición asentada: `src/chart/sparkline.rs:207` llama a
  `point_x(i, n, w, span, bucket, 0.0)`, y `point_x` (`src/chart/sparkline.rs:184-187`) reparte los puntos entre
  `x = 0` (primero, con span completo) y `x = w` (último), con un paso de `w * bucket / (span - 1)`.
- El hover es un `AreaChart` invisible encima (`src/perf.rs:427`) alimentado con `padded(..., span)`, es decir,
  un punto por índice de segundo en el mismo span.
- En gpui-kit, `AreaChart::scales` es compartida por el pintado y por el tooltip
  (checkout `rf-gpui@554c317`, `compat/gpui-component/src/chart/area_chart.rs:363` y `:379-385`), y el rango de
  puntos es `[start, start + ancho * (len - 1) / (point_count - 1)]` con `point_count = len`
  (`compat/gpui-component/src/chart/mod.rs:147`): el primer tick cae en 0 y el último en el ancho completo, el
  mismo reparto que `point_x` asentado. El estado del tooltip toma el índice más cercano y su tick
  (`area_chart.rs:552-565`): índice por `nearest_index(cursor.x)`, tick por `tick_at(index)`, y el punto del
  hover en ese tick.
- En la hora diezmada hay además una diferencia de concepto ya diseñada, no un descuadre: lo dibujado es el pico
  de cada bucket (`decimated`), mientras el hover nombra cada segundo (`padded` sobre `seconds`); dentro de un
  bucket (pocos segundos) el valor del tooltip puede no ser el pico que la línea dibuja ahí
  (`src/perf.rs:427` y `:343`).

**Desplazamiento por flujo (< 1 paso, solo mientras la línea se desliza).**

- Al pintar, la línea se desplaza a la derecha por `drawing.slide` (0..=1) veces el paso de un segundo:
  `src/chart/sparkline.rs:146-150`, con `step = w / (span - 1)` (`src/chart/sparkline.rs:201`). Es decir, mientras
  fluye, lo dibujado dista de su sitio asentado hasta un paso (en el minuto, `ancho/59`; en la hora diezmada,
  un segundo del span, no un paso de dibujo).
- El hover de gpui-kit no conoce ese flujo: sus ticks son fijos a los bounds del gráfico. Resultado: durante el
  deslizamiento posterior a cada muestra nueva puede verse hasta un paso de desfase entre la línea y el punto del
  tooltip; al asentarse (slide → 0), calzan.

**La caja del tooltip (gpui-kit, no nuestro).**

- La caja no se ancla al punto de datos sino al cursor: `Tooltip::new(cursor, bounds.size)`
  (`area_chart.rs:586`, checkout citado), con gap de 8 px, y su colocación la hace la dependencia
  (`compat/gpui-component/src/plot/tooltip.rs:596-605`): a la derecha del cursor si está en la mitad izquierda,
  a la izquierda si está en la derecha, y volcándose en vertical igual. Que la caja no toque la línea ni la
  tape es, por construcción de la dependencia, «caja junto al cursor», no un error de posición de datos.
- El punto y la línea de cruce del hover se deslizan con un spring hacia el dato
  (`plot/tooltip.rs:489-492`): con el cursor quieto asientan sobre el tick; moviendo rápido el ratón, el punto
  va rezagado un instante. Es el movimiento previsto por la dependencia («follow the cursor; the crosshair and
  dots glide to the data point», `area_chart.rs:585`).

**De dónde salen los «—».**

- `padded` (`src/perf.rs:371-377`) rellena por la izquierda con `None` hasta completar el span: son los segundos
  anteriores a que HyperTask empezara a recoger historia. El tooltip de ese punto devuelve `text::NO_VALUE`
  (`src/perf.rs:439-441`; `NO_VALUE` en `src/text.rs:325`), el mismo «—» honesto que el resto de la casa cuando
  un dato no existe, y su `y` se dibuja como 0 solo para el eje invisible (`src/perf.rs:431`). No es un dato
  perdido ni un cero inventado.

**Conclusión:** no es un defecto nuestro ni de esta tanda, ni hay un error objetivo en `src/chart/`. Es
comportamiento previo a la tanda 1 — el mismo `AreaChart` con `padded` y `tooltip_value` ya estaba en
`192d21b^:src/perf.rs` y la tanda 1 no tocó `chart()` — compuesto por tres efectos conocidos y acotados:
1. la caja sigue al cursor (gpui-kit) con su gap y su volteo en los bordes,
2. la línea fluye hasta un paso sin que el hover la siga, y el punto del hover se desliza con spring,
3. los «—» iniciales son segundos sin historia, por diseño.
No se tocó `chart/` y no se eleva escalamiento: corregir el (2) exigiría trasladar el hover con el flujo, un
cambio de contrato con la dependencia que excede esta orden; si se quiere perseguir, es tarea aparte.

## Verificación

**Verificado (comando + salida real):**

- Ids FNV con bucle de PowerShell verificado contra el valor conocido (§2): `29b4f21c` ✓, `983277c4`, `0c43fb4a`.
- Una sola corrida, sin cargo previo corriendo (comprobado antes de lanzarla; la orden pedía no lanzar otra si
  hubiera uno):
  `$env:RUSTUP_TOOLCHAIN='nightly-x86_64-pc-windows-msvc'; powershell -ExecutionPolicy Bypass -File scripts\probar.ps1 -SoloTests -TimeoutSec 540`
  Salida real resumida: `running 416 tests` → **`411 passed; 1 failed; 4 ignored`**, `RESULTADO: FALLA` solo por
  el fallo conocido de abajo. En verde, entre otros: los dos tests nuevos de esta tanda —
  `perf::tests::a_core_series_is_one_minute_on_a_percent_scale ... ok` y
  `perf::tests::the_hour_is_drawn_only_when_open_asked_for_and_built_for_that_device ... ok` —,
  el resto de `perf::tests` (13 en total con los 2 nuevos), y los de i18n que atan las claves nuevas:
  `every_text_in_the_code_has_an_english_entry`, `the_source_list_matches_the_english_table` y
  `locale_files_have_known_ids_and_the_same_placeholders`. El proyecto compiló (`Compiling hypertask …
  Finished test profile`).
  Único fallo: `win::icons::tests::a_program_without_its_own_icon_gets_the_generic_one` (pánico en
  `src/win/icons.rs:217`, `assertion failed: icon_for(&host, 32).is_some()`), el flake preexistente de la suite
  completa ya anticipado en la orden y documentado en la tanda 1 (pasa en solitario; carrera de caché de iconos).
  No se persiguió, según lo ordenado. Laboratorio del script: `D:\HyperTask-tmp\prueba-20261220-190454`.
- Clippy posterior, solo para cazar errores nuevos en estos archivos:
  `cargo clippy --all-targets --locked -- -D warnings` (mismo toolchain nightly) → exit 101 **solo por los 4
  preexistentes conocidos** (`src/procs/view.rs:1025`, `src/win/sensors.rs:62`, `src/win/filelock.rs:463-464`
  en el target de tests). **Ninguno señala `perf.rs`, `app.rs` ni `text.rs`.** Sin cargo vivo al terminar
  (comprobado: `NO-CARGO-ALIVE` tras ambas corridas).
- `git diff --check`: sin errores de whitespace (solo el aviso de CRLF de la bitácora). Rama sin cambiar
  (`experimental`), sin commits; archivos tocados: `src/perf.rs`, `src/app.rs`, `src/text.rs`, `src/i18n_en.rs`,
  `locales/_source.json` + informe y bitácora. Sin tocar el colector, `history`, `chart/` ni Memory/Gpu.

**No verificado (y por qué):**

- **La ventana real.** No se abrió HyperTask en esta sesión: la orden fijaba la verificación en tests + clippy.
  Quedan sin comprobar en pantalla, por tanto: que las pills no colapsan el panel al hacer clic, el cambio visual
  de span (minuto ↔ hora diezmada), la alineación de las dos columnas ya con datos, el wrap de las minis por
  núcleo en máquinas con muchos procesadores lógicos, y el comportamiento visual del tooltip descrito en §4.
  «Tests en verde» no es «funciona en ventana» (AGENTS §6): el toggle y las minis quedan funcionando *por
  construcción* según el criterio de «terminado» de la orden, pendientes del ojo del usuario.
- Build para ARM64 y release x64: no pedidos en esta orden; no corridos.
- El flake de `win::icons` no se re-corrió en `main` limpio en esta sesión: la orden manda reportarlo y no
  perseguirlo, y la tanda 1 ya documentó que pasa en solitario con y sin ese cambio.

## Desviaciones

1. **Memory/GPU conservan su hora al abrirse.** La lectura literal del punto 2 («la hora solo si
   `expanded && use_hour && …`») aplicada a todos los dispositivos habría quitado a Memory/GPU su única forma
   de ver la hora (no tienen toggle), contradiciendo el «Memory/GPU: sin cambios de comportamiento» de la
   propia orden. Se reconcilió así: `chart_is_hour` queda exacta como se pidió, y en `panels()` el `use_hour`
   efectivo es `s.use_hour || matches!(device, Device::Memory | Device::Gpu)` (`src/perf.rs:325`), con el
   porqué en comentario. Las pills y las minis siguen sin aparecer en Memory/GPU (§2 y §3), y su render no
   cambió. Si quien pidió la orden prefiere la lectura literal para todos, es quitar ese `||` en una línea.
2. **«Core {i}» literal, sin clave i18n** (`src/perf.rs:609`): la orden misma manda ese respaldo cuando no hay
   formato previo (no lo hay, §3) y rotula así la maqueta B. Queda señalado por si se prefiere una clave
   `Core {n}` en una tanda posterior.
3. **`collapse_panel` (Esc) no resetea `panel_hour`**: la orden solo nombra `toggle_panel` y `open_device`,
   y todo camino que vuelve a abrir un panel pasa por uno de los dos (ambos resetean, `src/app.rs:906` y
   `:925`), así que ningún panel hereda un span anterior. Se dejó tal cual lo escrito.
4. **Ids en las pills** (`perf-span-minute` / `perf-span-hour` con `device.id()`, `src/perf.rs:555` y `:573`):
   la orden no los pedía, pero todo elemento clicable de la casa lleva id (p. ej. la flecha de
   `src/procs/strip.rs:305`) y gpui identifica el elemento por él. Estilos y textos, los de la orden.
5. **Tamaño de texto de las pills `text_xs`**: la orden fijaba forma, borde, fondos y colores, no el tamaño;
   se tomó el de la insignia de salud del mismo panel y el de la maqueta (12 px).

Config: codificador · I1 · muse-ember-1.1 · 2 · escaló (no)
