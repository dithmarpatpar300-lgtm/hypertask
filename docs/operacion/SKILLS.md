# Skills · HyperTask

Qué apoyos existen de verdad aquí, cuándo valen la pena y cuándo no. Adaptado de Registro HIS: las reglas son las de `AGENTS.md`.

## 1. Cómo decidir

1. ¿La tarea cae en alguna fila del inventario (§3)? Si no, ninguna skill.
2. ¿El beneficio compensa el costo? Una skill carga cientos-cientos de miles de tokens de contexto.
3. Se anota la decisión en el informe («se usó X porque…» o «ninguna, porque…»). Si enseñó algo, una línea en `HERRAMIENTAS-registro.md`.

**Buscar skills nuevas:** el orquestador, al abrir cada fase o cuando una tarea no cae en ninguna fila. Se busca en https://skills.sh/ (sin ejecutar `npx skills`, que baja programas de terceros). Filtro: fuente conocida (`anthropics`, `vercel-labs`, `microsoft`), repo con > 100 estrellas, > 1 000 instalaciones si la tabla lo dice. Que no choque con lo ya instalado ni contradiga `AGENTS.md` §5–6. **Nadie instala nada sin el sí de Dithmar**: se le presenta nombre, qué hace, fuente, a qué se parece de las nuestras y la orden exacta. Cada búsqueda deja una línea en el registro, también si no encontró nada útil.

## 2. Críticas (siempre)

| Apoyo | Para qué |
| --- | --- |
| Read, Edit, Write, Grep, Glob | Leer, cambiar, buscar (un `grep` no cuenta como lectura de un archivo que se va a editar) |
| PowerShell 5.1 (sin `&&`; `; if ($?) { … }`) | Órdenes y scripts `.ps1` |
| Agentes `.opencode/agent/` + `explore`/`general` | El enjambre por rol |
| `scripts\preparar-lab.ps1` / `scripts\probar.ps1` | Laboratorio aislado y batería barata |
| `AGENTS.md` + `docs/trazabilidad/ESTADO-para-retomar.md` | Continuidad entre sesiones |

## 3. Instaladas (copiadas de Registro HIS, adaptadas a HyperTask)

Viven en `.opencode/skills/`. Cada una abre con un bloque «Adaptación HyperTask» que manda sobre el cuerpo heredado (ese cuerpo viene de `addyosmani/agent-skills`, MIT — ver su `LICENSE` en cada carpeta).

| Skill | Úsala cuando | No la uses para |
| --- | --- | --- |
| `constraint-driven-development` | Al abrir una fase sin barra de calidad escrita; si un agente baja el listón en silencio (tests saltados/borrados, supresiones nuevas, stubs). Los umbrales se escriben con lo que ya existe: clippy `-D warnings`, `cargo test --locked`. **No crea `CONSTRAINTS.md` en la raíz sin el sí de Dithmar** (si se aprueba, va en `docs/operacion/`) | Proyectos/prototipos de usar-y-tirar |
| `doubt-driven-development` | Toda decisión no trivial (cruza módulos, es de concurrencia o irreversible): revisión adversarial con contexto limpio — aquí, el `auditor`. Se pasa artefacto + contrato, **no** la conclusión del autor | Cambios mecánicos, leer/resumir código, una línea obvia |
| `observability-and-instrumentation` | Al agregar logging/métricas a una pieza que corre en la PC del usuario (p. ej. el colector): preguntas concretas primero, eventos estables, IDs de correlación. **Nada de datos de la PC del usuario en logs; sin servicio externo ni dependencia nueva sin el sí de Dithmar** | Diagnosticar un fallo de ahora mismo (primero reproducir) |

**No copiadas, a propósito:** `vercel-react-best-practices` (HyperTask es Rust/GPUI, no React) y la skill `mapa` de Registro HIS (su mapa `.mapa/` es específico de ese repo; si aquí se necesita orientación por partes, se construye una propia con el sí de Dithmar — ver `HERRAMIENTAS-registro.md`).

## 4. Registro

Líneas en `docs/operacion/HERRAMIENTAS-registro.md`: fecha, sesión, apoyo, para qué, ¿sirvió? (sí/no/parcial, una frase). También las búsquedas sin resultado y los fallos de herramienta repetidos.
