# gputaskman 0.4.4 (Windows x64) · estudio de solo lectura

**Objeto:** `C:\Users\Dithmar\Downloads\Compressed\gputaskman-0.4.4-windows-x64\` (build portable PyInstaller de `shanselman/gputaskman`).
**Método y límites:** solo lectura de archivos. No se ejecutó el binario salvo `--help` (principal y de los subcomandos `diff`/`record`/`summary`/`replay`) y `--version` (no existe: error, ver §2), con tope cumplido. No se corrió `--once`, `--json`, `--list-gpus` ni la TUI; no se compiló ni desensambló/desempaquetó el `.exe` (su código Python empaquetado **no** se leyó). La fuente principal de campos es la documentación completa embebida en `_internal\gputaskman-0.4.4.dist-info\METADATA` (103 948 bytes: es el README de GitHub del proyecto), más `README.txt` de la carpeta y la ayuda literal capturada. Todo lo que no está en esos textos se marca **no verificado**.
**Contexto HyperTask leído:** `AGENTS.md` (§5 reglas de código, §6 reglas sin excepción) y `Architecture.md` §6 (P4 · Performance, `Architecture.md:139-151`) y §8 (P6 · Tema/estado/i18n, `:167-180`), contrastados con el código actual: `src/win/pdh.rs`, `src/win/sensors.rs`, `src/win/hwinfo.rs`, `src/snapshot.rs`, `src/collector.rs`, `src/perf.rs`, `src/history.rs`. La sección §8 no aporta nada de GPU; el estado GPU de HyperTask sale de §6 + código.

---

## 1) Qué es gputaskman 0.4.4

Un «htop para lo que hay dentro de tu GPU»: monitor CLI/TUI que responde *qué proceso ocupa la VRAM, qué motor lo usa y, si es un LLM, cuánto es pesos / KV-cache / buffers*, no solo «cuántos GB van llenos». Texto literal del resumen en METADATA:4 y del README embebido (METADATA:23-34):

> "An htop for what's inside your GPU: per-process VRAM, engine load, and LLM weights / KV cache breakdown"
> "Task Manager says "15 GB used." This tries to answer: *by what? Model weights? KV cache? Your browser? The desktop compositor? And why is so much GPU memory in system RAM?*"

Alcance declarado (METADATA:36-41): cargas GPU locales (inferencia LLM, entrenamiento/fine-tuning, gráficos, vídeo); fuera de alcance CPU-only, NPU-only y nube. Avisa que es software temprano/experimental y que los desgloses GGUF son estimaciones (METADATA:45-46). Requisito Windows: driver WDDM actual y GPU NVIDIA o AMD según `README.txt:11-12`; el README completo añade Intel/Qualcomm por contadores WDDM, y Linux/WSL/macOS (fuera del interés de HyperTask). Sin Python, sin toolkit CUDA, sin administrador, sin claves API (METADATA:130-132). Build **sin firmar** (`README.txt:13`, METADATA:86-88). Advertencia de privacidad: los snapshots pueden contener rutas locales y nombres de modelo (METADATA:14 del README.txt de carpeta; METADATA:1230-1234).

### Archivos de la carpeta (166 ficheros, 27 705 027 bytes ≈ 26,4 MiB)

| Pieza | Detalle |
| --- | --- |
| `gputaskman.exe` | 7 455 330 bytes. Ejecutable PyInstaller (x64 nativo; hay build ARM64 separado, METADATA:71-74). Exige `_internal` al lado (`README.txt:3`). |
| `_internal\` (67 ficheros, 19 771 293 bytes en la raíz) | Runtime Python 3.13 embebido: `python313.dll` 6 142 688, `libcrypto-3.dll` 6 021 880, `libssl-3.dll` 1 308 920, `ucrtbase.dll` 1 361 448, `base_library.zip` 1 409 453, ~40 `api-ms-win-*` de ~22 KB, once `.pyd` (`_wmi`, `_ctypes`, socket/ssl…) y `psutil\_psutil_windows.pyd` (70 656). |
| `_internal\*.dist-info\` (10 paquetes) | Metadatos/licencias de dependencias: `gputaskman-0.4.4`, `nvidia_ml_py-13.615.71`, `psutil-7.2.2`, `textual-8.2.8`, `rich-15.0.0`, `pygments-2.21.0`, `markdown_it_py-4.2.0`, `mdit_py_plugins-0.6.1`, `mdurl-0.1.2`, `platformdirs-4.14.3`, `typing_extensions-4.16.0`. |
| `README.txt` | 642 bytes, 16 líneas: uso mínimo (ver §2). |
| `LICENSE` | 1 093 bytes: MIT, © 2026 Scott Hanselman (ver §6). |
| `PYTHON-LICENSE.txt` | 33 861 bytes: licencia PSF/Python. |
| `THIRD-PARTY-NOTICES.txt` | 340 bytes: remite a Python, bootloader PyInstaller, `nvidia-ml-py` y a los `dist-info`; «GPU libraries are provided by the installed driver» (el driver no se empaqueta). |
| `licenses\nvidia-ml-py\LICENSE.txt` | 1 613 bytes (BSD-3-clause de NVIDIA, ver §6). |
| `licenses\pyinstaller\COPYING.txt` | 32 604 bytes. |

Dependencias declaradas del paquete (METADATA:15-18): `nvidia-ml-py>=13.615.71` (bindings Python de NVML), `psutil>=7.2.2`, `textual>=8.2.8`; Python ≥3.11. Puntos de entrada en el paquete PyPI: `gputaskman` y alias `gtm` (`entry_points.txt`); en este ZIP portable solo viene `gputaskman.exe`. No hay capturas de pantalla en la carpeta (las que referencia el README, `docs/screenshots/*.png`, no están en el portable) ni ningún ejemplo de salida guardado.

Mapa de módulos según el propio README (METADATA:1316-1336, solo nombres/responsabilidad — no se leyó código): `pdh.py`/`dxgi.py` (contadores y enumeración Windows), `nvml.py`, `tcc.py`, `adl.py`/`amdsmi.py` (AMD), `procinfo.py` (runtime/ficheros mapeados), `gguf.py` (metadatos de modelo), `llm.py` (logs, sondeo HTTP local, desgloses), `collector.py`, `app.py`/`report.py`/`cli.py` (TUI/textoJSON/CLI), `diff.py`, `record.py`, `summary.py`, `replay.py`.

## 2) Interfaz: comandos, flags y modos de salida

Ayuda literal capturada (`--help`, ejecutado en esta sesión; `--version` no existe: `gputaskman: error: unrecognized arguments: --version`, exit 1):

```
usage: gputaskman [-h] [--once] [--json] [--gpu GPU] [--list-gpus] [--no-host]
                  [--no-system] [-i INTERVAL]

What's inside your GPU: per-process VRAM, engines, and LLM weights/KV-cache
breakdown.

options:
  -h, --help            show this help message and exit
  --once                print one snapshot and exit (no TUI)
  --json                print one JSON snapshot and exit (implies --once)
  --gpu GPU             show only this GPU (TUI default: all; one-shot
                        default: 0)
  --list-gpus           list selectable GPU adapters and exit
  --no-host             WSL: don't read Windows host GPU counters through
                        interop (WSL VM total, Windows apps)
  --no-system           don't sample system RAM/CPU: no TUI panel or RAM/CPU%
                        columns, no system section in --once/--json
  -i, --interval INTERVAL
                        refresh seconds (default 1)

gputaskman diff BEFORE.json AFTER.json compares two --json snapshots;
gputaskman record -o FILE appends one --json snapshot per interval to FILE;
gputaskman summary FILE summarizes a record file; gputaskman replay FILE plays
a recording back offline.
```

Subcomandos (ayudas literales capturadas, resumidas a sus flags):

| Comando | Flags | Efecto |
| --- | --- | --- |
| `gputaskman` (sin args) | `-i INTERVAL` (def. 1), `--gpu N`, `--no-host`, `--no-system` | TUI interactiva en vivo (Textual). Multi-GPU: cabecera+gráficos por GPU apilados y columna GPU en la tabla combinada (METADATA:621-626). |
| `--once` | `--gpu N` (def. 0), `--no-host`, `--no-system` | Un snapshot de texto y salir. Mismo colector que la TUI (METADATA:554). |
| `--json` | idem | Un snapshot JSON y salir (implica `--once`). |
| `--list-gpus` | — | Lista adaptadores seleccionables y sale (NVIDIA primero; luego otros vendors ordenados por memoria dedicada descendente; fuera de rango se rechaza, no se sustituye — METADATA:661-669). |
| `diff BEFORE AFTER` | `--json` | Compara dos snapshots `--json` (solo contadores medidos; ver §3.5). |
| `record -o FILE` | `--gpu N`, `-i`, `--duration S`, `--no-host`, `--no-system` | Añade (append) un `--json` por línea JSONL cada intervalo hasta Ctrl+C o duración; ~27 KB por snapshot de 52 procesos ≈ 100 MB/h a 1 s (METADATA:855-856). |
| `summary FILE` | `--json` | Media/pico por «run» de un `record` y top de procesos por VRAM pico (METADATA:869-891). |
| `replay FILE` | — | Reproduce un `record` en terminal, offline, sin muestrear (METADATA:893-917). |

Teclas de la TUI (METADATA:591-601): ↑/↓ seleccionar e inspeccionar · `s` ciclismo de orden (VRAM → GPU% → shared → paged → nombre → RAM → CPU%) · `c` ciclismo de gráficos (todos / un métrica) · `a` top / todos los procesos recogidos · `m` Full diagnostics ↔ Slim · `p` pausa · `?` ayuda de contadores · Esc cierra ayuda · `q` salir. Refresco por defecto 1 s (`-i 2` = cada 2). Modo **Full diagnostics** al arrancar: detalles extra en cabecera (driver/CUDA, PCI, modelo de driver, PCIe gen/ancho, compute capability, límites de potencia/reloj, estado de rendimiento, relojes secundarios de memoria/vídeo); **Slim** los oculta sin dejar de recogerlos ni afectar a `--once`/`--json` (METADATA:604-612).

### Ejemplos literales de salida que trae la documentación

No hay ningún volcado completo de `--once`/`--json` en la carpeta. Fragmentos literales que sí aparecen en el README embebido:

- Fila de proceso (macOS, misma tabla): `Python  AI  PyTorch+Metal  3.06 GB  99%` (METADATA:524).
- Cabecera Intel Linux: `GT 300/1250 MHz` con «no throttle reasons active» (METADATA:346-347).
- Nvidia Linux: `1.19 GB` frente a `1218 MiB` de `nvidia-smi`; y en la TUI «the server at 96% GPU% against 95% from `nvidia-smi pmon`» (METADATA:217-222).
- `diff` sobre un caso Vulkan: el estimado de KV-cache subió `+504 MB` pero la memoria dedicada medida solo `+83 MB` (Gemma 3, sliding-window: la estimación es cota superior) (METADATA:826-829).
- Comparación GGUF vs log en frío: «Qwen3-0.6B Q8_0 GPU weights 604.15 MiB / 604.15 MiB; KV 8 192 f16 896 MiB / 896 MiB; Gemma-3-270M weights 271.81 / 271.86 MiB; KV 4 096: 72 MiB (cota) vs 49.5 MiB con sliding-window» (METADATA:1221-1226).
- `summary` imprime por métrica una columna `READINGS` (cuántas muestras tenían valor; un `null` se salta, no cuenta como 0) y valores «exactly as recorded, never capped» (METADATA:875-885).

## 3) Inventario de información que entrega

Convención del documento: **medido** = contador del sistema/driver; **inferido/estimado** = calculado por gputaskman y etiquetado como tal; **runtime-reported** = dato que el propio servidor local declara por su API/logs. En JSON lo no disponible es `null`, nunca 0 inventado (METADATA:195,728-732). La lista es «completa según la documentación embebida»; el esquema JSON íntegro no está en la carpeta (**no verificado** — ver §7).

### 3.1 Por adaptador/GPU — identidad y capacidad

| Campo (etiqueta / JSON citado) | Unidad/tipo | Fuente probable según el README |
| --- | --- | --- |
| Nombre del adaptador | texto | DXGI (Windows) (METADATA:661-669,704-712) |
| Índice seleccionable `--gpu N` (NVIDIA primero; resto por memoria dedicada desc.) | entero | Enumeración DXGI no-software; `TCC/MCDM compute-only` añadidos tras los listados (METADATA:675-680) |
| Vendor / adapter key por LUID exacto | IDs | DXGI + `DisplayConfigGetDeviceInfo`→SetupAPI (METADATA:704-712) |
| `adapter.device_instance_id`, `adapter.identity_status` | texto | Resolución PnP (METADATA:711-712); en `ROOT\DISPLAY` usa nombre PnP y etiqueta «ROOT display adapter» (METADATA:705-706) |
| Dirección PCI (bus/dispositivo/función) y `adapter.pci_domain` | texto/enteros | Emparejamiento telemetría↔DXGI por ubicación PCI, no por nombre ni orden (METADATA:670-673,694-696). En TCC/MCDM se incluye el dominio PCI en JSON |
| Versión de driver | texto `a.b.c.d` | NVML/ADL/SMI; si el proveedor no la da, registro `DriverVersion` de la clave de driver del dispositivo PnP exacto (METADATA:109-111) |
| Versión CUDA | texto | NVML (cabecera Full; oculto en Slim) (METADATA:605) |
| Modelo de driver (p. ej. WDDM) | texto | NVML (METADATA:606) |
| Compute capability | texto `x.y` | NVML (METADATA:606) |
| Memoria dedicada total; memoria compartida total (capacidad) | bytes → GB/MB | DXGI `DedicatedVideoMemory`/`SharedSystemMemory` (heurística integrada ≤512 MiB dedicada = integrada, METADATA:104-106) |
| ¿Integrada o discreta? | bool/heurística | DXGI: dedicada ≤512 MiB y compartida mayor ⇒ integrada; su memoria local por proceso se muestra como Shared RAM (METADATA:104-107) |

### 3.2 Por adaptador/GPU — lecturas en vivo

| Campo | Unidad | Fuente (Windows) | Nota documental |
| --- | --- | --- | --- |
| VRAM usada (dedicada) y compartida usada | bytes | Contadores PDH de adaptador WDDM (`\GPU Adapter Memory(*)`: Dedicated/Shared Usage) | El total del adaptador es la referencia frente a la suma por proceso (METADATA:958) |
| Utilización GPU del dispositivo | % | Windows: motor WDDM más ocupado tras sumar procesos (en Intel/Qualcomm sin otro proveedor) (METADATA:102-104); NVIDIA: NVML; AMD: ADL/SMI (METADATA:98-99,719-721) | Un proceso CUDA puede contabilizar en el motor **3D** (METADATA:933) |
| Actividad de memoria («Mem activity») | % | NVML | **No** es ancho de banda en GB/s (METADATA:969-970) |
| Tráfico PCIe | GB/s aprox. (unidad no fijada en el texto leído) | NVML en NVIDIA; en AMD ADL: nº de lanes y lectura PCIe (METADATA:99,720) | En Slim permanece; con gen/ancho en Full |
| Generación y ancho PCIe | gen / lanes | NVML/ADL (METADATA:606,720) | Solo Full |
| Temperatura | °C | NVML; AMD: borde («edge») vía ADL (METADATA:98-99,720). En el ejemplo AMD Windows no estaba disponible (METADATA:99) | `N/A`/`null` si falta; gráfico 0–120 °C |
| Potencia actual | W | NVML; AMD ADL board/ASIC, SMI socket (METADATA:720-722) | Ejemplo: 339 W (METADATA:279) |
| Límite/cap de potencia | W | NVML (METADATA:605 «power/clock limits») | Si falta, no implica avería (METADATA:729-730) |
| Reloj SM (NVIDIA) / GFX (AMD) actual | MHz | NVML / ADL (METADATA:608-609) | Gráfico propio |
| Reloj de memoria y reloj de vídeo/encoder | MHz | NVML (METADATA:606 «secondary memory/video clocks») | Solo Full; el de vídeo forma parte de la vista de dispositivo (METADATA:544) |
| Límites de reloj | MHz | NVML (METADATA:606) | Solo Full |
| Estado de rendimiento (P-state) | texto | NVML (METADATA:606) | Solo Full |
| Alertas/razones de throttling | texto | NVML (permanecen en Slim, METADATA:609) | En Intel Linux: `throttle_reason_*` (METADATA:289) |
| Ventilador | RPM/% según proveedor | AMD ADL (METADATA:720); Linux hwmon (METADATA:229) | En Windows NVIDIA no se documenta en el texto leído: **no verificado** |
| Encoder / decoder (carga de vídeo) | % | NVML (SM/encoder/decoder en Linux, METADATA:191); en Windows vía WDDM/contadores de motor | Dos de los 8 gráficos son encoder y decoder (METADATA:613-614) |
| `counter_status` (string o `null`) | texto | Estado de emparejamiento/no-disponibilidad (p. ej. LUID de contadores ≠ DXGI en GPU-PV/VM, Sandbox) (METADATA:737-738) | Si no casa, procesos y uso = no disponibles, **no cero** |
| `counter_adapter_matched` | bool/`null` | Idem (false si no casa; `null` si la comprobación no aplica) (METADATA:737-738) |
| `memory_note` | texto | Aviso de que el «usado» Intel-Linux es suma de clientes (no aplica a Windows) | Se cita solo por completitud de la tabla (METADATA:291) |
| Historial de 8 series: GPU%, reloj SM/GFX, VRAM, actividad de memoria, temperatura, potencia, encoder, decoder | series | Colector interno | Escalas: % 0–100, temp 0–120 °C; potencia/reloj enseñan su escala bajo el gráfico (METADATA:613-617). Muestras en blanco = sin lectura; 0 se dibuja en la base |

### 3.3 Por proceso — memoria GPU medida (Windows/WDDM)

| Campo (etiqueta / JSON) | Unidad | Fuente | Nota |
| --- | --- | --- | --- |
| PID (+ nombre, y marcas `W:`/`H:<pid>` fuera de Windows) | entero | Sistema | En Windows multi-GPU, una fila por GPU (METADATA:622) |
| VRAM local (`vram_bytes`) | bytes | PDH `\GPU Process Memory(*)\Local Usage` (probable: el README nombra «Local Usage» y lo prefiere, METADATA:950-952) | Es **la** cifra principal; si faltan Local/NonLocal cae a Dedicated/Shared Usage (METADATA:951-952) |
| Shared / spill: RAM de sistema accesible por GPU | bytes | PDH `Non Local Usage` (probable, METADATA:961-962) | «Spill» **no** prueba desbordamiento: incluye buffers fijados a propósito (METADATA:961-963) |
| Dedicated/Shared (fallback) | bytes | PDH `Dedicated Usage` / `Shared Usage` | Incluye superficies **compartidas** entre procesos: sumar filas duplica (DWM/app/csrss) (METADATA:948-953). Ejemplo: DWM 15,3 GiB (viejo) vs 1,4 GiB Local |
| Total Committed | bytes | PDH (probable `\GPU Process Memory(*)\Total Committed`) | Insumo del cálculo siguiente |
| Paged (estimado) | bytes | `max(Total Committed − Local − NonLocal, 0)` | **Estimación**, no traza de expulsión ni medida de pagefile; menos fiable con fallback (METADATA:965-967). `null` si falta cualquier insumo (METADATA:731-732) |
| `vram_bytes` usado en ranking `summary` | bytes | Idem | Solo bytes **medidos**; sin bytes medidos la fila sale `n/a` (METADATA:883-885) |
| Resto no atribuido | bytes derivado | Total del adaptador (la referencia) | No es un campo JSON citado en el texto; la barra de categorías se normaliza a la baja si la suma supera el total, con valores de leyenda en crudo y etiqueta (METADATA:958-959) |
| `vram_resident_bytes`, `gtt_resident_bytes` (referencia, no sumables) | bytes | Linux DRM fdinfo | Solo Linux; en Windows no se documentan. Se listan marcados como no-Windows |
| `vram_unattributed_reason` | texto | Linux DRM | No-Windows (completitud) |
| `vram_inferred_by` (`*` matched / `?` guess) | texto | WSL: contextos `vmwp.exe` emparejados por orden/edad | No-Windows; la idea de marcar inferencia sí es rescatable (§5) |

### 3.4 Por proceso — actividad por motor y clase

| Campo | Unidad | Fuente | Nota |
| --- | --- | --- | --- |
| `gpu_pct` (GPU% del proceso) | % | Motor más ocupado del proceso (PDH `\GPU Engine(*)\Utilization Percentage` por instancia `pid_…_engtype_…`) | En `summary` nunca se capa a 100 al mostrar media/pico; solo se invalida si es no-finito, negativo o >1000% (con `engine_unavailable_reason`) (METADATA:877-881) |
| `engines` (desglose por motor: 3D, compute, copy, vídeo encode/decode…) | % por motor | Mismas instancias PDH agrupadas por `engtype` (en Linux DRM: render/compute/copy/video/video-enhance, METADATA:294) | En Windows el tipo se lee del nombre de instancia; CUDA puede aparecer en 3D (METADATA:933) |
| `engine_unavailable_reason` | texto | Validación de rango/origen | (METADATA:880) |
| Clase del proceso (AI, 3D/game, browser, compositor, decisión?… ) | etiqueta | Evidencia: runtime DLL + memoria/motores (`decision?` para hints de nombre, METADATA:1089) | Etiquetas citadas: `AI`, `3D/game` vía Vulkan (METADATA:346), `HIP` en Linux |
| Runtime detectado (CUDA, HIP, Vulkan, Direct3D, ggml, ONNX Runtime, PyTorch+Metal…) | texto | DLLs/archivos mapeados del proceso (METADATA:545-546,934) | Detección, no prueba de ejecución GPU de cada biblioteca (METADATA:934). En Linux, un proceso con `/dev/kfd` (HIP/ROCm) muestra motores `n/a` (METADATA:265-267) |

### 3.5 Modelo / LLM (inferido, estimado o declarado por el runtime — nunca medido por contador)

| Campo | Unidad/tipo | Origen |
| --- | --- | --- |
| Nombre del modelo (amable Ollama `qwen3:14b`, LM Studio, HF `org/repo`) | texto | Manifiestos de stores, API local, rutas (METADATA:977-982) |
| Evidencia de identificación: `api` > `mapped` > `cmdline` > `path-arg` > `installed`; «confirmado» si hay 2 de {api, mapped, cmdline} incl. api o mapped | enum + bandera | API/memoria/cmdline/rutas/validadas (METADATA:1042-1054). `path-arg` solo no confirma nada (METADATA:1079-1083) |
| Tipo/taxonomía: LLM, decisión, embedding/reranker, speech (STT), difusión | enum (`kind`, `kind_hint`, `kind_label` en JSON) | Claves del header GGUF (`decision.type`, `pooling_type`, `stt.*`, capas+contexto causal) (METADATA:1056-1060,1091). Sin header: hint por nombre conocido (`openjev`, `laya`, `julia-1`, `lev`, `kev`) (METADATA:1086-1092) |
| Arquitectura, cuantización, nº de capas | texto/enteros | Header GGUF (METADATA:549-551) |
| Pesos en GPU (estimado) | bytes (MiB en ejemplos) | Metadatos GGUF + offsets de tensor (METADATA:923-924); validado contra log en los ejemplos de §2 |
| Coste KV-cache estimado | bytes | GGUF + `-c` (contexto) (METADATA:549-551). En sliding-window (Gemma) es cota superior (METADATA:1226) |
| Buffers de cómputo / resto | bytes | Logs del runtime (`-lv 4 --log-file`) o inferencia; el resto se etiqueta runtime/desconocido, no «contexto CUDA exacto» (METADATA:1205-1209) |
| Desglose weights/KV/compute por proceso y suma separada de lo medido | bytes etiquetados | `diff` lista segmentos de log y estimados **aparte** de los totales medidos; nunca se suman (METADATA:796-799) |
| Contexto (`-c`) del servidor | tokens | CLI / `/props` (METADATA:552,1154) |
| Slots ocupados (`slots_busy`), throughput | enteros / tok·s⁻¹ aprox. | `/slots`, `/metrics` de llama-server (METADATA:552,976) |
| `llm.server.requests_running`, `requests_waiting` | enteros ≥0 | `/metrics` (llama.cpp/vLLM); running puede caer a slots ocupados (METADATA:1180-1190) |
| `llm.server.kv_cache_usage` | fracción 0–1 (se muestra %) | Pool KV del runtime — **no** memoria GPU (METADATA:1187,1194-1195) |
| `llm.server.models[].name`, `llm.server_source` (`process`/`parent`/`null`) | texto/enum | `/v1/models` propio o del padre verificado (vLLM/Foundry); ID declarada por API, no prueba de residencia (METADATA:1006-1010) |
| `llm.server` ausente/`null` por gauge inválido | `null` | 0 declarado se conserva como 0 (METADATA:1189-1190) |
| Ficheros de modelo presentes (`model_files[].sources`) | rutas+fuentes | Mapped/cmdline/path-arg/instalado (METADATA:1080) | Archivo mapeado ≠ residente en GPU (METADATA:39-40) |
| Huge pages / residency del fichero | `resident: null` si no observado | (METADATA:1081) | No-Windows factual aquí |

Runtimes con soporte documentado (METADATA:974-987): llama.cpp/llama-server (GGUF, logs, `/props`, `/v1/models`, slots, throughput; gauges `/metrics` **solo fixture**), Ollama (runners, blobs GGUF, `/api/ps`, `server.log`), LM Studio (`/api/v1/models`, solo fixture), vLLM (firmas de arranque/workers, `/v1/models` y `/metrics`, solo fixture), Foundry Local (`/models/loaded`, validado en Snapdragon), stable-diffusion.cpp (solo ficheros, sin desglose), caché HF, Handy (settings + log acotado), WinML/servicios auxiliares (solo contadores genéricos). El sondeo es solo a puertos locales ya conocidos del propio proceso/padre, con topes (0,5 s, 4 MiB, sin redirect con clave) y la clave `--api-key` nunca se guarda ni se imprime (METADATA:1162-1172,1199-1203).

### 3.6 Sistema (no-GPU, pero lo entrega siempre salvo `--no-system`)

| Campo | Unidad | Fuente |
| --- | --- | --- |
| Panel System: RAM total/usada (+swap/pagefile) y uso CPU de la máquina | bytes, % | psutil; en Windows la lista de procesos vía `NtQuerySystemInformation` porque psutil por-proceso tardaba ~6 s/1000 procesos (METADATA:751-753,773-774) |
| `system.cpu`, `system.ram` | % y bytes | Idem; presente también en `record`/`summary` |
| RAM por proceso (`rss` en JSON de sistema) | bytes | Working set (RSS): **no** es el «Memory (active private working set)» del Administrador (METADATA:759-761) |
| `private` por proceso (solo en `--once`/`--json`) | bytes | Commit cargado al proceso en Windows; `null` fuera de Windows (METADATA:760-761) |
| CPU% por proceso (`cpu_pct`) | % de la máquina | Tasa entre muestras; proceso nuevo/reutilizado: `…` una pasada; <0,5% en blanco (METADATA:762-764) |
| Top-10 por `rss` y por `cpu_pct`; `denied` (procesos no describibles); `cost_ms` | listas/conteo/ms | (METADATA:773-774). `s` ordena también por RAM/CPU% y los desconocidos van últimos |
| Identidad para emparejar: `started_at`, `denied`, tamaño de lista | epoch s | (METADATA:807-814). Si el mismo PID tiene `started_at` a >2 s, es otro proceso: en `diff` sale `gone`+`new`, nunca un cambio falso |

### 3.7 `diff` / `record` / `summary` / `replay` (datos que entrega, no campos GPU nuevos)

- `diff`: compara solo contadores **medidos** de dispositivo y proceso; empareja por PID → nombre+puertos → nombre único; valida adaptador (`adapter_check`: `pci`|`key`|`name-only`, METADATA:816-822); movimientos <16 MB se ocultan en texto pero van en JSON (METADATA:802-805).
- `record`: JSONL, un snapshot `--json` por línea, append-only con flush por línea (`taken` epoch) (METADATA:838-853).
- `summary`: por run — media/pico de VRAM usada, memoria compartida, carga GPU, temperatura, potencia (sección `device`) y RAM/CPU de sistema si existe; top procesos por `vram_bytes` pico con su GPU% pico. Un `null` se omite (no vale 0); métrica sin lecturas se omite (METADATA:869-886).
- `replay`: mismas vistas (sin gráficos de historia ni inspector) a velocidad 0,5×–4× respetando huecos de `taken` (METADATA:913-917).

## 4) Cómo lo presenta

**Tres superficies con el mismo colector:** TUI (`gputaskman`), texto (`--once`), JSON (`--json`) (METADATA:554,841). El texto/JSON es de **un** adaptador (def. GPU 0; `--gpu N` para otro) sin cambiar el formato; la TUI por defecto muestra **todos** (METADATA:669).

**Agrupación y orden.** Por dispositivo: una cabecera por GPU con nombre, barra de memoria y avisos de procedencia/disponibilidad, más sus gráficos; en multi-GPU, tabla de procesos combinada con columna GPU y una fila por (proceso, GPU) (METADATA:621-624). La tabla de procesos se ordena con `s` ciclando VRAM (primero en la lista) → GPU% → shared → paged → nombre → RAM → CPU%, desconocidos al final; `a` alterna «top» frente a todos (METADATA:594-596). ↑/↓ abre el inspector del proceso seleccionado (dashboard y inspector con scroll independiente en terminales cortos, METADATA:618). ⌀140 columnas ≈ tabla completa legible (METADATA:603).

**Detalle frente a resumen.** Dos niveles de cabecera: **Full diagnostics** (todo lo de §3.1–3.2, incluidos driver/CUDA/PCI/bus, gen/ancho PCIe, compute capability, límites, P-state, relojes secundarios) y **Slim monitoring** (solo identidad, barras de memoria, avisos, utilización, throughput PCIe, temperatura, potencia actual, reloj SM/GFX, alertas de throttle, gráficos, procesos e inspector) (METADATA:604-610). Los 8 gráficos de historial siempre recogidos; `c` foca uno o «All charts» (METADATA:613-615).

**Formato, unidades y redondeo.**

| Aspecto | Regla documentada |
| --- | --- |
| Memoria | Etiquetas `GB`/`MB`/`MiB` para unidades binarias (GiB/MiB) (METADATA:969); ejemplos con 2 decimales en GiB (`3.06 GB`) y MiB en comparaciones (`936 MiB`, `604.15 MiB`) |
| Porcentajes | Enteros en tabla/TUI en los ejemplos (`99%`, `96%`, `82%`, `339 W`) y con decimales donde el dato es fino (`3.12%`, `0.4 W`; CPU% de sistema en blanco si <0,5%, METADATA:764). En `summary` se muestran **sin capar** a 100 (METADATA:877) |
| No disponible | `N/A` en texto/TUI y `null` en JSON; jamás 0 fabricado (METADATA:195,728-732). En tablas Linux el hueco se deja en blanco en vez de 0 (METADATA:192,237) |
| Otros | Temperatura `°C`, potencia `W`, relojes `MHz` (`300/1250 MHz` actual/máx.), PCIe sin unidad fijada en el texto leído |
| Si la suma por proceso supera el total del adaptador | La barra de categorías se normaliza para caber; la leyenda conserva valores crudos y se etiqueta la normalización (METADATA:958-959) |
| Marca de inferencia (WSL/contenedores) | `*` = tamaño exacto de Windows con dueño inferido; `?` = dueño adivinado; `n/a` = sin contexto asignable (METADATA:434-436). En Windows nativo no se usan estas marcas |
| Estados | `starting` (primera muestra del host WSL ≈2,5 s), `unmatched`, avisos en `counter_status` (METADATA:373-375,393) |

**Colores/símbolos:** el README embebido describe la TUI Textual y barras («memory bars») pero no fija paleta ni símbolos concretos en el texto leído; las capturas referenciadas no vienen en el portable. **No verificado** en esta carpeta.

**Procedencia siempre visible:** cada cifra se etiqueta medida / inferida / estimada / declarada por el runtime (METADATA:554,796-799,841-842) y la ayuda integrada (`?`) «explains the counters and their limits» (METADATA:599). Es probablemente su decisión de presentación más valiosa para HyperTask (§5).

## 5) Qué es rescatable para el detalle técnico de GPU en HyperTask

### 5.1 Lo que HyperTask ya tiene hoy (con evidencia de código)

- **PDH de motor, una sola cifra por proceso y otra global:** contadores `\GPU Engine(*)\Utilization Percentage` (`src/win/pdh.rs:128`) reducidos a (a) el motor más ocupado del sistema sumando procesos por motor y capando a 100 (`src/win/pdh.rs:158,219-228`) y (b) el motor más ocupado por PID (`gpu_by_pid`, `src/win/pdh.rs:80,160,319-332`), asignado al proceso **solo por PID** en `collector.rs:356` → `ProcInfo.gpu: f32` «busiest GPU engine, 0..=100» (`src/snapshot.rs:36-37`). Es el «GPU%» de la columna GPU (`src/procs/table.rs:388,462`), del total de cabecera (`table.rs:401`), de la tarjeta (`src/procs/strip.rs:88`) y del inspector solo si >0 (`src/inspector/model.rs:376-400`). **Se descarta el tipo de motor** (el nombre de instancia trae `engtype_3D/VideoDecode…`, `pdh.rs:220,342`) y el adaptador/LUID.
- **Memoria GPU por adaptador (uso), no por proceso:** `\GPU Adapter Memory(*)\Dedicated Usage`/`Shared Usage` (`src/win/pdh.rs:132-133`) → `GpuMemory { adapter: String LUID-texto, dedicated, shared }` (`pdh.rs:54-68,149,305-317`), sin capacidad emparejada y reducido en historial a **suma de todos los adaptadores** (`src/history.rs:108-110,156-158`).
- **Identidad/capacidad estática:** DXGI `EnumAdapters1`/`GetDesc1` → nombre, `DedicatedVideoMemory`, `SharedSystemMemory` y versión de driver por `CheckInterfaceSupport` (`src/win/hwinfo.rs:116-122,341-375`). Se muestra en el subtítulo del panel GPU y en detalles estáticos (dedicada/compartida/driver) (`src/perf.rs:92,128-133`); **los detalles en vivo del panel GPU están vacíos** (`Device::Gpu => Vec::new()`, `src/perf.rs:203`).
- **Sensores:** nombre + temperatura + ventilador por DXGI + `D3DKMTQueryAdapterInfo(KMTQAITYPE_ADAPTERPERFDATA)` (`src/win/sensors.rs:23-29,77-123`), mostrados **solo en la página Sensores** (`src/sensors.rs:137-144`), nunca en Rendimiento ni en gráficos.
- **Historial:** series GPU% / dedicada / compartida de 3600 puntos (1 h) en memoria (`Architecture.md` §4.7), compartida entre adaptadores sumada.
- **Proceso (equivalente a su panel System):** CPU% de máquina y memoria (working set privado) ya existen en `ProcInfo` (`src/snapshot.rs:30-33`); no hay Top-10 de sistema ni columna ‘private commit’ separada de `private_bytes` ya recogido (`snapshot.rs:46-47`)… en rigor `private_bytes` **sí** se recoge, aunque su uso visible no es el de gputaskman.

### 5.2 Tabla campo-a-campo: gputaskman → HyperTask hoy → aporte

| Campo gputaskman (Windows) | ¿Lo tenemos hoy? | Fuente Windows equivalente en HyperTask | ¿Llamada nueva? |
| --- | --- | --- | --- |
| Nombre de adaptador | Sí (DXGI) | `hwinfo.rs:341-375` | No |
| Capacidad dedicada / compartida | Sí (DXGI, estático) | `hwinfo.rs:368-369` | No (falta emparejar por LUID con el uso; hoy `GpuMemory.adapter` es texto LUID sin join) |
| Versión de driver | Sí (parcial: solo `CheckInterfaceSupport`) | `hwinfo.rs:362-365` | No; el fallback por registro PnP de gputaskman sería llamada nueva menor |
| VRAM usada por adaptador | Sí, pero solo suma en historial/strip; el panel GPU no muestra «usado/total» | PDH Dedicated/Shared Usage `pdh.rs:132-133` | No: es superficie, no llamada |
| Utilización GPU por adaptador | **No**: una sola cifra global (motor más ocupado sumando todos los adaptadores) | Mismas instancias PDH agrupadas por LUID ya presentes en `busiest_engine` (`pdh.rs:221-228`) | No: dejar de colapsar |
| Utilización GPU por proceso | Sí (motor más ocupado, cap 100) | `gpu_by_pid`/incorporación por solo PID | No; mejora: identidad PID+FILETIME (hoy solo PID, riesgo ya anotado en Architecture §4.5) |
| **Desglose por motor (3D/Compute/Copy/VideoEncode/VideoDecode) por proceso y dispositivo** | **No** (se aplasta al máximo) | `engtype` ya viene en el nombre de instancia PDH (`pdh.rs:220`) | **No: cero llamadas nuevas**, solo no descartar |
| **VRAM local por proceso (`vram_bytes`)** | **No** (no hay bytes GPU por proceso en ninguna parte) | PDH `\GPU Process Memory(*)\Local Usage` (nombre estándar; el README confirma «Local Usage», METADATA:950) | **Sí, menor**: 1–2 contadores PDH más en la misma query/hilo del colector |
| **Shared/no-local por proceso** | **No** | PDH `Non Local Usage` (idem) | **Sí, menor** (misma tanda) |
| **Total Committed por proceso** | **No** (existe `pagefile_bytes` de proceso, otra cosa) | PDH `Total Committed` (probable) | **Sí, menor** |
| **Paged estimado por proceso** | **No** | Fórmula de gputaskman sobre los tres anteriores (METADATA:965) | No tras lo anterior; etiquetar «estimado» |
| Fallback Dedicated/Shared por proceso | **No** | PDH `Dedicated Usage`/`Shared Usage` por **proceso** | **Sí, menor**; con aviso de doble conteo DWM |
| Resto no atribuido (total − Σ procesos) y aviso si Σ > total | **No** | Derivado de lo anterior + total de adaptador (ya en PDH) | No tras contadores por proceso |
| Driver model (WDDM x.y), versión CUDA, compute capability | **No** | NVML | **Sí, decisión nueva** (ver §5.3) |
| Dirección PCI / dominio / device-instance PnP; vendor/device IDs | **No** (el `VendorId` DXGI se descarta) | `DXGI_ADAPTER_DESC1` (vendor/device, ya disponible en la llamada actual) + SetupAPI/`DisplayConfigGetDeviceInfo` para PCI/PnP | Parcial: vendor sin llamada nueva; PCI/PnP = **sí, llamada nueva acotada** |
| Potencia actual y límite (W) | **No** | NVML (NVIDIA) / ADL·SMI (AMD) | **Sí, decisión nueva** (§5.3) |
| Relojes SM/GFX, memoria, vídeo + límites (MHz) | **No** (CPU MHz sí, otra cosa) | NVML/ADL | **Sí, decisión nueva** |
| Estado de rendimiento / alertas de throttling | **No** | NVML | **Sí, decisión nueva** |
| Actividad de memoria (%) | **No** | NVML | **Sí, decisión nueva** |
| Throughput PCIe y gen/ancho | **No** | NVML / ADL | **Sí, decisión nueva** |
| Encoder/decoder del dispositivo (%) | **No** como series (se aplastan dentro del busiest) | PDH por `engtype` VideoEncode/VideoDecode (suma por adaptador) | No: mismo remanente que el desglose por motor |
| Temperatura GPU en Rendimiento/gráficos | **Parcial**: existe en Sensores (`sensors.rs:140`), no en el panel GPU | D3DKMT PERFDATA ya usado (`win/sensors.rs:102-123`) | No: mover/compartir la lectura (decidir cadencia: hoy Sensores; el colector no la lleva en `Snapshot`) |
| Ventilador en Rendimiento | **Parcial**: Sensores (`sensors.rs:141`) | Idem | No |
| Listado `--list-gpus` ordenado NVIDIA→resto por dedicada | **No** hay selección de adaptador (los paneles unen nombres con `", "`, `perf.rs:92`) | DXGI ya enumerado | No; es superficie/estado |
| Multi-GPU: fila por (proceso, GPU), totales por adaptador | **No**: todo se suma/colapsa entre adaptadores | LUID ya presente en nombres PDH de motor y memoria | No en llamadas; sí en modelo de datos (snapshot por adaptador) |
| Runtime detectado por DLL mapeadas (CUDA/HIP/Vulkan/D3D/ggml/ONNX) | **No** | Enumeración de módulos/archivos mapeados del proceso | **Sí, mecanismo nuevo** y caro: gputaskman lo presupuesta (150 ms/refresco, caché) — choca con la regla de coste del colector de 1 s |
| Clase AI/3D/browser/compositor | **No** | Derivada de runtime+motores+memoria | Tras lo anterior; heurística propia |
| Modelo: nombre, evidencia, arquitectura, cuantización, capas | **No** | Leer cabeceras GGUF / stores / cmdline de terceros | **Sí, ámbito nuevo completo** |
| Pesos / KV / buffers estimados y desde logs | **No** | Matemática GGUF + parseo de logs del runtime | **Sí, ámbito nuevo completo** |
| Estado de servidor local: contexto, slots, throughput, `requests_*`, `kv_cache_usage`, modelos por API | **No** | HTTP loopback a puertos que escuchan otros procesos + manejo de `--api-key` ajena | **Sí, ámbito nuevo** y con implicaciones de seguridad/privacidad (HyperTask no sondea terceros; AGENTS §6) |
| Panel System + Top10 RAM/CPU + `denied`/`cost_ms` | Parcial (hay CPU%/memoria por proceso, no panel ni tops) | Ya en `Snapshot`/colector | No en llamadas GPU; fuera del detalle GPU pedido |
| `diff`/`record`/`summary`/`replay` offline | **No** | Serializar snapshots (HyperTask no persiste series GPU: 1 h en memoria, Architecture §4.7) | **Sí, formato/persistencia nueva** (decisión de producto aparte) |
| Etiquetas de procedencia (medido/inferido/estimado) y `null` ≠ 0 | **No**: GPU por proceso no listado = 0,0 (`collector.rs:356`); dispositivo sin PDH = `—` solo a nivel global | — | No: disciplina de datos en snapshot/UI |

### 5.3 Qué pediría llamadas/dependencias nuevas (resumen de riesgo)

1. **Sin ninguna llamada nueva (solo dejar de descartar lo que PDH ya da):** desglose por motor y por proceso (parsear `engtype`), utilización y encoder/decoder **por adaptador** (agrupar por LUID), y separar totales por adaptador en vez de sumarlos. Es el grueso del valor por proceso… excepto la memoria.
2. **Contadores PDH nuevos en la misma query (riesgo bajo, mismo hilo, sin admin):** `\GPU Process Memory(*)` Local Usage / Non Local Usage / Total Committed (+ Dedicated/Shared por proceso si se quiere el fallback con aviso DWM). Es la única vía estándar de «VRAM por proceso» en Windows y la que el propio HyperTask ya usa a nivel de adaptador (`pdh.rs:132-133`). Coste a medir: son arrays wildcard más por segundo; deben ir en el colector (AGENTS §5.1) y degradar por contador como hoy (`pdh.rs:110`).
3. **NVML/ADL (riesgo medio-alto y decisión de dependencia):** potencia, relojes, límites, P-state, throttling, actividad de memoria, throughput PCIe, CUDA/compute capability, y en AMD temperatura/borde, ventilador, lanes. En Rust sería cargar la DLL del driver (`nvml.dll`, presente con el driver NVIDIA; ADL similar en AMD) vía FFI — no empaquetar bindings Python ni DLLs del vendor. AGENTS §5.4: «sin dependencia nueva sin el sí de Dithmar»; además exige `cfg` ARM64 correcto (hybrids: la telemetría debe emparejarse con el adaptador DXGI por PCI/LUID o no atribuirse — la lección más cara de gputaskman, METADATA:670-673,737-738). Alternativa honesta sin NVML: mostrar `—`/`N/A` y conservar temperatura/ventilador D3DKMT que ya tenemos.
4. **Mecanismo nuevo de inspección por proceso (riesgo medio, coste alto):** módulos mapeados/cmdline de terceros para runtime y modelos. Toca procesos ajenos, exige presupuestos estrictos y cacheo; el inspector actual ya lee detalles bajo demanda con topes (`Architecture.md` §5.7), pero el escaneo continuo de gputaskman (1–50 ms/proceso, 150 ms/refresco) no cabe en el pase de 1 s sin rediseño.
5. **Sondeo HTTP local y parseo GGUF/logs (riesgo alto de ámbito):** es I+D de producto (entrelazar llama.cpp/Ollama/vLLM/LM Studio/Foundry/Handy…), con superficie de seguridad (claves `--api-key` de terceros, redirects, puertos). Recomendación: **fuera** del detalle técnico de GPU de HyperTask salvo encargo expreso; si algún día, como módulo opt-in separado y sin tocar el colector.

### 5.4 Campos GPU que hoy NO mostramos (lista corta para el encargo)

Por proceso: **VRAM local (bytes), shared/no-local (bytes), total committed (bytes), paged estimado (bytes)** y el **desglose por motor 3D/Compute/Copy/VideoEncode/VideoDecode** (hoy un único % = motor más ocupado). Por adaptador: **utilización propia (no global), encoder%, decoder%, actividad de memoria%, potencia (W) y su límite, relojes SM/GFX/memoria/vídeo y límites, estado de rendimiento/throttling, throughput PCIe y gen/ancho, versión CUDA, compute capability, modelo de driver, dirección PCI/dominio e IDs de proveedor/dispositivo, resto no atribuido**; y en superficie: **fila por (proceso, GPU) en multi-GPU, «usado/total» VRAM en el panel GPU, temperatura/ventilador dentro de Rendimiento**. Todo lo de runtime/modelo/LLM (DLLs, nombres de modelo, pesos/KV/buffers, estado de servidor) tampoco existe.

## 6) Licencia / licitud de rescatar la información

Licencia raíz del proyecto (literal de `LICENSE:1-3`): «MIT License — Copyright (c) 2026 Scott Hanselman», con el permiso estándar MIT de uso/copia/modificación/distribución y la condición de incluir el aviso de copyright en copias o partes sustanciales (`LICENSE:5-13`). Metadatos del paquete: `License-Expression: MIT` (METADATA:6).

Conclusión práctica (sin copiar código, como pide el encargo): **las ideas y los datos/campos no son protegibles por copyright**; rescatar el *inventario de campos*, las unidades, las fórmulas públicas de estimación (p. ej. paged = max(commit−local−nonlocal, 0), que es aritmética sobre contadores documentados por Microsoft) y el comportamiento observable es lícito sin pedir permiso. Aun así, HyperTask ya se autoimpone escribir desde la documentación de Windows y no portar código de terceros (AGENTS §5.4), así que la vía limpia es: implementar contra PDH/DXGI/NVML-ADL documentados por Microsoft/NVIDIA/AMD, sin mirar el Python de gputaskman, y sin necesidad de aviso MIT si no se copia código. Si algún texto literal de su README se reutilizara en la interfaz, incluir el aviso MIT correspondiente.

Componentes de terceros en el ZIP (solo a efectos de no arrastrarlos): Python bajo licencia PSF (`PYTHON-LICENSE.txt`), PyInstaller (`licenses\pyinstaller\COPYING.txt`), `nvidia-ml-py` bajo licencia BSD-3 de NVIDIA (`licenses\nvidia-ml-py\LICENSE.txt:4-14`: conservar aviso, sin endorsement), y el resto bajo sus `dist-info\licenses` (Textual/Rich/psutil, etc.). Nada de eso entra en HyperTask: NVML/ADL los aportaría el driver ya instalado (el propio THIRD-PARTY dice que las bibliotecas GPU las provee el driver instalado), y habría que respetar los términos del driver, no los de gputaskman.

## 7) No verificado

- **Nada de la ejecución real**: no se corrió `--once`, `--json`, `--list-gpus` (solo `--help` tras el flag), ni la TUI. No hay salida real capturada en esta máquina: todos los ejemplos literales vienen del README embebido. El esquema JSON completo, el orden exacto de columnas de `--once` y la paleta de la TUI **no están** en la carpeta.
- **Código no leído**: el Python dentro de `gputaskman.exe`/`_internal` no se desempaquetó ni se inspecionó (solo metadatos `dist-info` y textos). Los nombres de contadores PDH por proceso (`Local Usage`, `Non Local Usage`, `Total Committed`) se infieren de las etiquetas que usa el README al describirlos y de la nomenclatura estándar `\GPU Process Memory(*)` documentada por Microsoft; su disponibilidad exacta en esta Windows/driver no se comprobó (habría que enumerar contadores, sin ejecutar el binario de terceros).
- **El propio README marca como no validados en hardware** (entre otros): Multi-GPU en Windows, Intel Arc B580 y Qualcomm (solo contadores mock), AMD SMI en Windows y workloads Vulkan/ROCm, TCC en hardware real, gauges `/metrics` de llama.cpp y vLLM en vivo, LM Studio de extremo a extremo, y recuperación hot-plug de adaptadores (METADATA:99-100,108,631,652-656,725,976-979,1343-1353).
- **HyperTask tampoco se ejecutó** para este estudio: su estado GPU se afirma desde el código fuente citado y desde `Architecture.md` §6/§4 (que ya declara sin verificar en vivo la primera muestra PDH, `Architecture.md:144,245`). Verificar en esta PC qué contadores por proceso existen (y su coste por pase) es trabajo del encargo de implementación, no de este estudio.
- Si campos de `D3DKMT_ADAPTER_PERFDATA` más allá de `Temperature`/`FanRPM` pudieran dar relojes/potencia sin NVML no se afirma: el código actual solo extrae esos dos (`src/win/sensors.rs:121`) y el resto de la estructura no se consultó en el crate `windows 0.62` para este informe.

---

*Estudio de solo lectura · sin ejecutar el binario salvo `--help`/`--version` · sin copiar código de gputaskman.*
