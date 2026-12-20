# Plantilla de encargo

La primera línea es la asignación. El resto debe bastarse solo: si una instrucción resulta equivocada o imposible, el agente lo explica y propone, no lo aplica a ciegas ni lo arregla en silencio.

```text
Asignación: <nivel: orquestador/planificación/codificación/...> · clase <M|I1|I2|D1|D2|D3|A|E1|E2|V|R1|R2|R3|U|T1|T2|T3> · rol <…> · Muse-Ember 1.1 · presupuesto <min> · riesgo <bajo|medio|alto>

Objetivo (qué cambia para la persona, en una frase):
…

Lecturas (lista cerrada; si no hay, decirlo y el agente consulta antes de recorrer):
- AGENTS.md
- <archivo:línea o sección>

Archivos que toca (frontera; fuera de aquí no se escribe):
- …

Qué hacer (pasos numerados; los valores ya decididos, literales):
1. …
2. …

Cómo se prueba (comando exacto y resultado esperado; contraprueba si aplica):
…

Qué cuenta como terminado:
- [ ] <criterio verificable>
- [ ] cruce: 0 conflictos con <ramas vivas>  (si la orden une en una rama viva)
- [ ] carpeta de laboratorio cerrada y borrada, con su acta

Límites (repetir solo los que no están en AGENTS.md §6):
…

Entrega: informe en docs/trazabilidad/<fase>/<NN>-<tema>.md con
lo hecho (archivo:línea), cada criterio verificado/no verificado con comando y salida,
línea «Config: <rol> · <clase> · muse-ember-1.1 · <min> · escaló (sí: motivo / no)»,
y bitácora en docs/trazabilidad/<fase>/avance/<rol>.md.
```

Reglas al redactarlo:

- Si dos órdenes compiten por los mismos archivos, el orquestador desempata y lo escribe.
- Órdenes del tamaño justo: se juntan las que tocan los mismos archivos; no se parte una tarea de una hora en seis órdenes.
- El código vuelve a quien lo pidió solo si el riesgo es medio o alto; en bajo, el Codificador lo une tras la prueba dirigida.
