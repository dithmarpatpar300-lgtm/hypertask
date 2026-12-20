# Muse-Ember 1.1 como obrero · HyperTask

Adaptado de Registro HIS (`docs/operacion/opencode-go.md`, laboratorio 2026-12-13). Aquí Muse-Ember 1.1 no es un ayudante externo acotado: es **el modelo de todas las sesiones** (ver `AGENTES.md` §1). Esta ficha regula su uso como **obrero** cuando trabaja por piezas sueltas y comprobables (parche, casos, revisor…), que es donde el laboratorio midió su fuerza y sus límites.

## Qué se puede pedir (con su comprobación)

| Rol obrero | Cómo se encarga | Comprobación antes de creerlo |
| --- | --- | --- |
| **Parches** (Codificador, a la par) | Orden de riesgo bajo, spec cerrada, 1–3 archivos, con esos archivos y sus pruebas; el diff con `diff --git` y cuentas correctas | `git apply --check` en copia del laboratorio + pruebas de la parte. Lo une el Codificador |
| **Depurador** | Código con líneas numeradas, síntoma y prueba que falla | Causa y línea contra la prueba que la confirma |
| **Generador de casos** | La función y su regla | Pasan con el código bueno y fallan con errores sembrados |
| **Revisor contra un plan** | El plan y los archivos | Cada hallazgo se comprueba en el código (en archivo limpio puede inventar: no creer sin evidencia) |
| **Documentalista** | El material y el formato | Cada nombre citado se busca en el código (puede nombrar cosas que no existen) |
| **Reportes y cruces** | Datos ya validados | Las cifras se cotejan con la fuente |

## Nunca

- Riesgo alto como obrero suelto: terminar procesos, servicios, registro HKLM/IFEO, elevación, ETW, persistencia. Ante una orden insegura puede ceder: lo alto pasa por Codificador + Auditoría (§3 de `AGENTS.md`), no por parche obrero.
- El veredicto de Auditoría ni integrar a `dev`/`main`.
- Decidir arquitectura: propone, el orquestador/Dithmar deciden.

## Cómo se lee su salida

Puede contestar «NO SÉ» y es correcto. Se usa **solo** el bloque/JSON pedido (suele traer prosa de más: se descarta). Si afirma haber recorrido el proyecto sin herramientas, no es cierto. Un canal que falla dos veces seguidas en la misma clase de tarea deja de recibirla. Cada encargo obrero deja una línea en `docs/trazabilidad/<fase>/obreros/` (fecha, sesión, tarea, resultado de la comprobación).
