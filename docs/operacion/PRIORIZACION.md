# Priorización · HyperTask

Adaptado de Registro HIS. Decide **cuántos roles entran** en el ciclo de una tarea (el riesgo × tamaño); `AGENTES.md` decide con qué rol/modelo.

## 0. Cuándo hay agente y cuándo no

- Por omisión lo hace el orquestador si cabe en ~20 min.
- Un agente solo si la tarea es grande **y** se puede hacer en paralelo con otra cosa útil.
- Ningún agente pasa de 30 minutos; si se demora, avisa antes de la media hora y se recorta el alcance.

## 1. Nivel del encargo

| Nivel | Tamaño / riesgo | Ciclo |
| --- | --- | --- |
| Ligero | Chico, riesgo bajo (AGENTS §3) | Ejecutor o Codificador; lo barato del orquestador; sin auditoría en directo |
| Enfocado | Medio, o riesgo medio | Codificador + una revisión (quien pidió **o** Auditoría por tandas, nunca las dos) |
| Completo | Riesgo alto, o cierre de versión | Codificador + quien pidió + Auditoría; al cerrar versión, además `ensayador` independiente (puerta obligatoria a `main`) |

## 2. Pruebas caras

Una sola vez, quien entrega (ver `pruebas.md`). El orquestador repite solo lo barato: `cargo test --locked` de la pieza tocada y clippy sobre los archivos tocados cuando duda.

## 3. Hallazgos: gravedad × costo

Cada hallazgo de auditoría lleva **gravedad** (bloqueante/alto/medio/bajo) y **costo de corregir** (1–4), y una casilla:

| Casilla | Cuándo |
| --- | --- |
| Corregir ya | Bloqueante, o medio/alto con costo 1–2 que bloquea el «terminado» |
| Planificar | Medio/alto con costo 3–4: entra como orden propia, en su prioridad |
| Al pasar | Bajo (o medio de costo 4 sin riesgo): se arregla si se toca la pieza |
| Aceptar o aplazar por escrito | Solo lo decide Dithmar, con el motivo anotado |

Regla de desempate: lo que puede dañar el sistema del usuario o colgar la ventana no se aplaza por costo.
