# F3 · Propuesta Performance — mockups y plan

**Fecha:** 2026-12-20 · **Rama:** `experimental` · **Clase:** U (maquetas para el visto bueno) + A (diseño)
**Base visual:** captura real de Dithmar (i5-12400F, 32 GB, 3 discos, Ethernet, RTX 3070) — los mockups usan esos mismos datos.
**Mockups (HTML + PNG en `mockups/`):** A `mockup-overview.png` · B `mockup-cpu-expanded.png` · C `mockup-disk-expanded.png`

> Nota de método: el generador de imágenes de la cuenta no tenía saldo, así que los mockups se construyeron en HTML/CSS fieles al tema oscuro actual y se capturaron a PNG con Edge headless. Son recreaciones de diseño, no capturas de la app.

## 1. Diagnóstico (por qué hoy se siente «general»)

De la captura y del estudio F2 (`Architecture.md` §6):

1. **Cada panel muestra un solo número** (4.9 %, 12.1/31.8 GB, 0.0 %, 197 Kbps) y una gráfica sin datos secundarios. El resto de lo que el colector ya recoge no aparece en la vista general.
2. **El detalle expandido existe pero es flaco:** al hacer clic se abre a todo el ancho (200 px) con líneas de texto en vivo + de hardware (`src/perf.rs:366,410-420`); no hay toggle 1 min / 1 hora visible, ni columna de detalle completa, ni mini-gráficas por núcleo.
3. **La gráfica se reconstruye cada frame** (`sparkline.rs:63-85`, verificado en F2): cualquier mejora visual debe respetar el presupuesto de CPU de la ventana (el README admite que Balanced ya supera el 6 % solo en charts). Nada de rediseñar el motor: reutilizar `chart/flow` tal cual.

**La buena noticia:** casi todo lo que falta mostrar **ya está en el `Snapshot`** — no hacen falta llamadas nuevas al sistema para la fase 1:

| Dato del mockup | ¿Ya existe? | Dónde |
| --- | --- | --- |
| CPU MHz actual | ✅ | `DeviceLoad.cpu_mhz` (`src/win/pdh.rs:77`) |
| Procesos/hilos/handles | ✅ | `Snapshot` (`src/snapshot.rs:87-110`) |
| Base speed, cores, logical, virtualización, cachés L1/L2/L3 | ✅ (una vez) | HWInfo (`src/win/hwinfo.rs`, vía `blocking::run`) |
| Committed / cached de RAM | ✅ | `Snapshot.mem_committed/mem_cached` |
| Disco: read/write B/s, response ms | ✅ | `DiskLoad` (`src/win/pdh.rs:21-31`) |
| Disco: tipo, capacidad, salud (temp, endurance, spare) | ✅ (una vez) | HWInfo + Sensores |
| Red: rx/tx separados por adaptador, link speed | ✅ / parcial | `NicLoad.rx_bps/tx_bps` (`src/win/pdh.rs:45-49`); link speed en HWInfo |
| GPU: VRAM dedicada/compartida | ✅ | `GpuMemory` (`src/win/pdh.rs:54-58`) |
| GPU: driver version | ✅ (una vez) | HWInfo (DXGI) |
| Por núcleo: carga actual y serie de 1 min | ✅ | `CoreLoad` + `Histories` por núcleo |
| Hora completa (3600 puntos) | ✅ en memoria | `Histories.hour()` — hoy solo se usa en el panel abierto |
| Serie histórica de throughput de disco (read/write) | ❌ nueva (solo presentación) | saldría de los `DiskLoad` que ya llegan cada segundo; hay que guardarla en `Histories` |

## 2. La propuesta, en tres capas

### Capa 1 — Vista general enriquecida (mockup A)

Mismo grid, mismos colores de vivienda por dispositivo. Cada panel gana **una línea secundaria de contexto** y, donde aplica, una insignia:

- **CPU:** `3.87 GHz · 270 processes · 12 logical`
- **Memory:** `Committed 14.2 GB · Cached 3.1 GB · Available 19.7 GB`
- **Disk N:** insignia de salud (`● Healthy`, verde; ámbar si Warning, rojo si Failing) + `SSD · Read …/s · Write …/s · Resp … ms`
- **Network:** `Down … · Up … · Link 1 Gbps` (hoy solo se ve la suma)
- **GPU:** `VRAM 1.2 / 8.0 GB · Shared 0.3 GB · Driver 566.36`

Y el panel bajo el cursor/seleccionado lleva el aro de foco (borde del color del dispositivo), como pista de «esto se expande». **Cero llamadas nuevas; cero series nuevas.**

### Capa 2 — Detalle expandido completo y técnico (mockups B y C)

Al hacer clic en un panel (hoy ya se expande; esto lo completa sin cambiar el gesto):

- **Gráfico grande con toggle `1 minute | 1 hour`** (la hora ya se retiene en memoria; hoy solo aparece diezmada sin control visible).
- **Columna derecha «Details»** con todo lo técnico que ya se recogió:
  - *CPU:* Utilization, Speed (MHz en vivo), Processes, Threads, Handles, Base speed, Sockets, Cores, Logical processors, Virtualization, L1/L2/L3 cache, Up time.
  - *Disco:* Model, Type (SSD NVMe / HDD), Capacity, Active time, Read/Write speed, Response time, Health (+badge), Temperature, Endurance used, Available spare, Partitions.
  - *Memoria:* In use / Available, Committed (limit), Cached, hardware (total instalada, velocidad, slots — ya en HWInfo).
  - *Red:* por adaptador rx/tx, link speed, dirección (HWInfo).
  - *GPU:* Dedicated/Shared usage, driver version, modelo (HWInfo).
- **CPU además:** fila de mini-gráficas por núcleo (los `CoreLoad` ya llegan por segundo; su serie de 1 min ya se guarda en `Histories`).
- **Disco además:** segunda gráfica de throughput read/write. **Esta es la única serie nueva** (fase 2): `Histories` guardaría read/write B/s por disco a partir de los valores que ya llegan.

### Capa 3 — Calidad visual (transversal, solo presentación)

- Escala explícita en cada gráfica (100 % / 75 % / 50 % / 25 % en detalle; techo «bonito» en red como hoy) con etiquetas tenues.
- Área bajo la línea con degradado del color del dispositivo (hoy el relleno es plano), línea de 2 px, rejilla muy tenue.
- Tipografía tabular para las cifras (no saltan de ancho al cambiar de valor).
- `—` honesto cuando un dato no existe (sin GPU counters, disco sin salud legible), nunca un cero inventado — misma regla que ya usa el colector.
- Animations off (rustyfiles) ⇒ todo estático, como hoy; nada de esto puede bloquear el hilo de ventana (AGENTS §5.1).

## 3. Qué NO cambia

- El motor de recolección (colector 1 s, PDH, HWInfo una vez) ni una sola llamada nueva en la fase 1.
- `chart/flow` y `motion`: se reutilizan tal cual (la reconstrucción por frame de `sparkline` es deuda conocida de F2 §13.5; no se toca en esta fase).
- Processes y el resto de páginas: intactos.

## 4. Fases de implementación propuestas (una orden por fase, al Codificador)

| Fase | Alcance | Riesgo | Prueba |
| --- | --- | --- | --- |
| **F3-1** | Capa 1: línea secundaria + insignias de salud en el overview, desde datos ya presentes | Bajo | `cargo test` de las funciones puras que formatean; captura en ventana aislada |
| **F3-2** | Capa 2 sin throughput: detalle expandido con toggle 1 min/1 h, columna Details completa por dispositivo y mini-gráficas por núcleo (CPU) | Medio (solo presentación) | ídem + recorrido visual en las 5 tarjetas |
| **F3-3** | Serie de throughput de disco en `Histories` + segunda gráfica en el detalle de disco | Medio (toca `history.rs`, presentación) | prueba de la serie nueva (push/lectura) |
| **F3-4** | Pulido capa 3 donde falte (degradados, etiquetas de escala, números tabulares) | Bajo | visual |

Ninguna fase toca llamadas al sistema nuevas ni el hilo de ventana; si al implementar algo no está en el `Snapshot`/HWInfo esperado, se escala (disparador 2) en vez de inventar una lectura.

## 5. Decisión que espero de Dithmar

1. ¿Van las tres capas en ese orden, o algún panel (p. ej. GPU) se recorta?
2. ¿El toggle `1 minute | 1 hour` queda también visible en las tarjetas del overview (mini), o solo en el detalle expandido?
3. ¿La insignia de salud del disco se muestra también en el overview (mockup A) o solo al expandir (mockup C)?

Con tu sí, redacto las órdenes F3-1… al Codificador, una por fase.
