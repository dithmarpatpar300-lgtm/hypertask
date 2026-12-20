# Agentes, clases y sesiones · HyperTask

Adaptado de Registro HIS (`docs/operacion/AGENTES.md`). **Un solo modelo: Muse-Ember 1.1** (`opencode-go/muse-ember-1.1`) en todos los roles. Lo que diferencia a un encargo no es el modelo sino: clase → rol, contexto mínimo, presupuesto de tiempo, autonomía y revisión. Se usa la configuración mínima capaz, con confiabilidad según el riesgo.

## 1. Clasificación de las tareas

La clase sale de «qué falta decidir», no del tamaño. Clasifica el orquestador y lo escribe en la asignación. Si parece de dos clases, manda la de más capacidad (columna de revisión). Ante la duda E1/E2 → **E2**. Si no se sabe qué falta decidir → A o R3.

| Clase | Qué es | En HyperTask |
| --- | --- | --- |
| **M** Mecánica | Todo decidido; cambio literal | Bump de versión en los sitios que la llevan, textos ya aprobados, renombre, copiar una huella |
| **I1** Implementación guiada | Diseño cerrado: contrato/firma y pruebas definidas | Componente de una maqueta aprobada, columna nueva con su regla, prueba de un cambio cerrado |
| **I2** Implementación con decisiones | Hay que decidir cómo, en zona de riesgo | Colector/concurrencia, `blocking::run`, schema de estado/reglas, ETW, servicios, elevación |
| **D1** Depuración evidente | Mensaje claro, causa localizada | Error de clippy, un test con diff claro |
| **D2** Depuración distribuida | Varios componentes, causa no evidente | Ruta simulada que choca con un snapshot viejo, orden de filas |
| **D3** Depuración difícil | Intermitente, carga, concurrencia, sistema externo | Flake bajo carga, algo que solo pasa en Win10/ARM64, cuelgue de una llamada COM |
| **A** Arquitectura/diseño | Decisiones que se propagan | Contrato colector↔UI, persistencia, frontera con rustyfiles, nueva página |
| **E1** Auditoría de rutina | Riesgo bajo/medio | Docs, textos, un componente visual, refactor chico |
| **E2** Auditoría crítica | Puede perder/exponer datos o tocar el sistema | Terminar procesos, servicios, HKLM/IFEO, elevación, ETW, `deploy`/release |
| **V** Validación/ensayo | Demostrar con procedimiento conocido, aparte de quien entrega | Ensayo de release (§version-y-kit), repetir una medición con la PC libre |
| **R1** Búsqueda en el repo | Ubicar algo | «¿dónde se usa `HYPERTASK_CONFIG_DIR`?» |
| **R2** Investigación externa | Fuentes | Documentación de Windows APIs, nunca inventadas |
| **R3** Investigación para decidir | Arquitectura | Estudio previo a una A |
| **U** Maquetas/diseño visual | Pantalla para el visto bueno | Mock de una página nueva |
| **T1** Docs con datos dados | Actualizar | Estado, bitácora, LEEME desde el informe |
| **T2** Docs que definen reglas | Redactar método | Este documento, una guía |
| **T3** Mover docs | Con manifiesto aprobado | Pasar una fase cerrada a `docs/legacy/` |

## 2. Matriz clase → rol → sesión

Todos en Muse-Ember 1.1. «Sesión» = tipo de sesión de trabajo (ver §3).

| Clase | Rol (`.opencode/agent/`) | Contexto típico | Revisión | Autonomía |
| --- | --- | --- | --- | --- |
| M | `ejecutor` (o el orquestador, si cabe en minutos) | Solo los archivos nombrados | Comprobación automática (`grep`, el test); el orquestador mira el diff | Ninguna: si algo no está en el encargo, se detiene |
| I1 | `codificador` | Archivos + contrato + pruebas | Pruebas de quien entrega + lo barato del orquestador; auditoría según riesgo (AGENTS §3) | Baja: sigue la especificación y escala las dudas |
| I2 | `codificador` | Ídem + codependencias | Auditoría E2 del diff | Media: decide lo local, escala lo estructural |
| D1 | Orquestador o `codificador` | El error y su pieza | La prueba que fallaba, ahora en verde | Media |
| D2 | `depurador` | Piezas implicadas | Reproducir antes y después | Media |
| D3 | `depurador` (hasta 2 hipótesis en paralelo, cada una en su carpeta; si comparten recurso escaso, en serie) | Ídem | Reproducción demostrada; si toca sistema, E2 | Media, con hipótesis escritas |
| A / R3 | `arquitecto` | Spec + lo ya decidido | Crítica cruzada si es irreversible; sí de Dithmar para implementar | Alta para proponer; **ninguna para implementar** |
| E1 | `auditor` | Spec + commit/diff exacto | El orquestador confirma hallazgos | Alta para buscar; ninguna para corregir |
| E2 | `auditor` | Ídem | El orquestador decide la casilla de cada hallazgo | Igual |
| V | `ensayador` | El kit/release y su procedimiento | Veredicto con evidencia | Baja: procedimiento fijo |
| R1 | `explore` (built-in) | — | Se comprueba lo que devuelve | — |
| R2 | `general` | Fuentes citadas | Lo no verificado, marcado | Media |
| U | `general` con la skill de diseño aplicable | Identidad de rustyfiles | Sí de Dithmar sobre la maqueta | Media dentro de la identidad aprobada |
| T1 | `ejecutor` | Material dado | El orquestador lee el resultado | Baja |
| T2 | Orquestador o `general` | — | El orquestador; Dithmar si es para él | Media |
| T3 | `documentalista` | Manifiesto aprobado | `-Simular` antes y comprobación después; el manifiesto lo aprueba Dithmar | Ninguna: solo mueve lo que el manifiesto nombra |

**Perfiles:** Explorer = `explore`; Architect = `arquitecto`; Implementer = `codificador`/`ejecutor`; Debugger = `depurador`; Auditor = `auditor`; Documentalista = `documentalista`; Validator = quien entrega (pruebas caras una vez) + `ensayador` al cerrar versión.

## 3. Sesiones de trabajo (tipos y condicionales)

Una **sesión** es un encargo acotado a un agente, con asignación escrita. Condiciones de uso:

| Sesión | Cuándo abrirla | Condicionales / límites |
| --- | --- | --- |
| **Orquestador** (principal) | Siempre; es quien abre las demás | Si la tarea cabe en ~20 min, la hace él y no abre ninguna. Commit solo él, en `dev` |
| **Planificación** (`arquitecto`, `depurador`-diagnóstico, especialistas) | Decisión abierta o causa desconocida | Entrega diseño cerrado (archivos, contratos, pruebas, sin preguntas abiertas) u orden al Codificador. No escribe código |
| **Codificación** (`codificador`) | Orden cerrada (I1/I2/M con código) | Única que escribe código. Máx. 2 órdenes a la vez; abre obreros temporales (tope 3) por rama/zona |
| **Ejecución mecánica** (`ejecutor`) | M/T1 literal | Sin decisiones; comprobación automática al final |
| **Depuración** (`depurador`) | D1/D2/D3 | Hipótesis escritas; reproducción obligatoria antes del arreglo |
| **Auditoría** (`auditor`) | E1/E2 según riesgo; y completa por versión | No corrige. Recibe commit exacto; forma su lista antes de leer el informe de quien entregó |
| **Ensayo** (`ensayador`) | Al cerrar versión (V) | Independiente de quien armó; veredicto «listo/no listo» |
| **Documentación** (`documentalista`) | T3 con manifiesto | Solo mueve lo nombrado; `-Simular` antes |
| **Exploración** (`explore`/`general`) | R1/R2/R3-apoyo, U | Sin escritura de código |

**Condicionales transversales:** ningún agente > 30 min (aviso antes); nunca dos agentes sobre la misma base/archivos a la vez; frontera de carpetas escrita en el encargo; si aparece un disparador (§4) la sesión se detiene y escala, no cambia de alcance sola.

## 4. Escalamiento (con un solo modelo)

Disparadores válidos (escribir cuál y la evidencia):

1. Más de una interpretación razonable y elegir cambia el resultado.
2. El alcance se sale del encargo (hay que tocar un archivo no nombrado, o la causa/riesgo está en otra parte).
3. Contradicción entre especificación, código, pruebas o lo aprobado.
4. Riesgo de daño al sistema del usuario, de exponer datos de su PC, o de dejar HyperTask colgado.
5. La solución cambia la arquitectura (contrato colector↔UI, persistencia, frontera rustyfiles).
6. Concurrencia/carreras (dos escritores, timers, eventos fuera de orden).
7. Toca `main`, un release o lo que se publica.
8. Hipótesis no verificable, o dos intentos fallidos con la misma idea.

«Es difícil» o «por si acaso» **no** son disparadores. Formato: `ESCALAR · disparador N · evidencia (archivo:línea o salida) · lo hecho · lo que falta`. Escalar = relanzar la tarea en el rol de la clase superior pasándole el hallazgo (la decisión cerrada de un rol caro baja la ejecución a `codificador`/`ejecutor`). Tope: 2 escalamientos; si no resuelve, el orquestador toma la tarea o pregunta a Dithmar.

## 5. Auditoría

La pregunta no es «¿parece funcionar?» sino «¿de qué maneras podría estar equivocado aunque parezca funcionar?»: supuestos falsos, casos límite, efectos laterales, contradicciones con lo aprobado, seguridad/sistema, mantenibilidad, lo que la prueba no cubre. Cada hallazgo: id, `archivo:línea`, reproducción, gravedad (bloqueante/alto/medio/bajo), costo de corregir 1–4, evidencia (medido/leído/no verificado), casilla propuesta (corregir ya / planificar / al pasar / aceptar o aplazar por escrito) y la corrección propuesta, sin aplicar. Una regresión es, como mínimo, medio. Lo que puede afectar al sistema del usuario no se aplaza por costo.

## 6. Implementación

El implementador sigue la especificación, cambia lo mínimo, respeta contratos, no introduce arquitectura ni dependencias no pedidas, corre las pruebas que le tocan y reporta desviaciones. Si la especificación no alcanza o se contradice, no improvisa en silencio: escala (§4).

## 7. Paralelización

Sí: módulos independientes con frontera escrita (p. ej. `src/procs/` y `src/perf.rs`), búsquedas `explore` sobre preguntas distintas, hipótesis D3 independientes, auditorías de áreas distintas, documentos que no se tocan. No: dos agentes sobre los mismos archivos, ni sobre el recurso escaso único (la ventana real de prueba: solo hay una HyperTask a la vez). Después, el orquestador consolida.
