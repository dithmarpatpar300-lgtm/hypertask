# F3 · Rescate de GPU desde gputaskman (backlog, sin implementar aún)

**Fuente:** `gputaskman-estudio.md` (solo lectura del paquete 0.4.4; licencia MIT © Scott Hanselman — se rescatan campos, ideas y fórmulas, **nunca código**). Este documento es el backlog técnico para cuando toque la GPU; no se implementa en la tanda CPU/Disk/Network en curso.

## Lo que gputaskman hace bien y nosotros no

### Por proceso (lo más valioso; ámbito Windows/WDDM)
1. **Memoria GPU por proceso:** VRAM local, RAM compartida/no-local, total *committed* y *paged* estimado `max(commit − local − nonlocal, 0)`, con preferencia Local/Non-Local sobre Dedicated/Shared (que duplica a DWM).
2. **Desglose por motor:** 3D / Compute / Copy / VideoEncode / VideoDecode por proceso, en vez de un único % = motor más ocupado.
3. **Procedencia etiquetada** (medido / inferido / estimado / runtime) y `N/A`/`null` honesto en vez de 0 fabricado (hoy el proceso sin GPU sale 0,0 %).
4. **Aviso de inconsistencia** cuando Σprocesos > total del adaptador.

### Por adaptador
5. Utilización **propia por adaptador** (hoy colapsamos todos en una cifra), encoder/decoder %, resto no atribuido, y «usado/total» en el panel GPU (hoy `details()` de GPU devuelve vacío, `src/perf.rs:203`).
6. Fila por (proceso, GPU) en multi-GPU.

### Solo con NVML del driver (FFI — decisión de dependencia, AGENTS §5.4)
7. Potencia y límites, relojes SM/memoria/vídeo con límites, P-state/throttling, actividad de memoria %, throughput PCIe y gen/ancho, CUDA/compute capability, PCI/dominio e instancia PnP.

### Fuera de alcance recomendado
8. Runtime por DLL mapeadas, identificación de modelo/GGUF y sondeo HTTP a servidores LLM: ámbito nuevo con superficie de seguridad propia; solo con encargo expreso.

## Qué costaría en HyperTask (del estudio)

| Rescate | Llamadas nuevas | Esfuerzo |
| --- | --- | --- |
| Desglose por motor por proceso + por adaptador | **Ninguna**: el `engtype_` y el LUID ya vienen en los nombres de instancia PDH que hoy descartamos (`src/win/pdh.rs:128,319-332`) | Parseo de instancias en el colector + presentación |
| Memoria GPU por proceso (local/shared/committed/paged) | Añadir contadores `\GPU Process Memory(*)` a la **misma** query PDH del colector | Contadores nuevos en `win/pdh.rs` + `Snapshot` + columna/detalle |
| Usado/total y utilización propia en el panel GPU | Ninguna (datos ya presentes: capacidad/driver DXGI, temp en Sensores) | Solo presentación (como la tanda en curso) |
| Potencia/relojes/PCIe/throttling | NVML/ADL por FFI | **Decisión de Dithmar** (dependencia, AGENTS §5.4) |
| Runtime LLM/DLL | APIs nuevas + red local | Encargo expreso; no recomendado por defecto |

## Orden propuesto para la GPU (cuando toque)

1. **GPU-1 (sin llamadas nuevas):** panel GPU con usado/total y utilización por adaptador; detalle con encoder/decoder si PDH lo separa.
2. **GPU-2 (contadores en la misma query):** memoria por proceso (local/shared/committed/paged) en el inspector/columna, con procedencia etiquetada y `—` honesto.
3. **GPU-3 (parseo de instancias):** desglose por motor por proceso y fila (proceso, GPU).
4. **GPU-4 (solo con tu sí a la dependencia):** NVML para potencia/relojes/PCIe/throttling.
