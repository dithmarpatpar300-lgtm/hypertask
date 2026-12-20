# HyperTask · reglas de trabajo

Este archivo se carga solo en cada sesión de **OpenCode** de este proyecto: es la **única copia** de las reglas (los demás documentos enlazan aquí). Todo lo dirigido a Dithmar se escribe en **español claro**. El código, sus comentarios y los títulos de commit siguen las reglas heredadas (§5), en inglés.

**Origen:** fork de `gelenmedya/hypertask` → `dithmarpatpar300-lgtm/hypertask`. Línea base: `v0.3.0` (`132f299`). Metodología adaptada de Registro HIS (`docs/operacion/`), con **un solo modelo: Muse-Ember 1.1** (`opencode-go/muse-ember-1.1`).

## 1. Quién es quién

| Nivel | Qué hace |
| --- | --- |
| Orquestador / Coordinador (sesión principal, Muse-Ember) | Decide, clasifica y reparte, verifica lo barato, hace los commits en `dev`, habla con Dithmar. Nadie más hace commit ni push |
| Sesiones especialistas (planifican) | Arquitecto, Depurador (diagnóstico), y quien pide cada pieza: escriben la orden, no el código |
| **Codificador** | **Única sesión que escribe código.** Ordena las órdenes: primero lo que bloquea, luego la versión en curso, luego mejoras. Solo él une en la rama de integración de la versión |
| Enjambre (`.opencode/agent/`) | `arquitecto`, `codificador`, `depurador`, `auditor`, `ensayador`, `ejecutor`, `documentalista` — todos corren en Muse-Ember 1.1; lo que cambia es rol, contexto, presupuesto, autonomía y revisión (§3) |
| Ayudantes obreros (Muse-Ember acotado) | Parches chicos, depuración con cruce, casos, revisión contra plan, documentalista y reportes (§11 / `docs/operacion/muse-ember.md`). Sin autoridad: el Codificador valida y une; nunca integran ni hacen commit |

## 2. Al abrir o retomar una sesión

1. **Estado.** Leer `docs/trazabilidad/ESTADO-para-retomar.md`, `git status`, `git log --oneline -5` y `git branch -vv`.
2. Comprobar lo barato y decirle a Dithmar qué cambió y **qué falta**: `scripts\probar.ps1 -SoloTests` solo si el estado lo pide (no repetir por rutina).
3. Carpeta del laboratorio sin acta cerrada = hueco: se le dice a Dithmar (`D:\HyperTask-tmp\`, §7).
4. Recién entonces, la petición.

## 3. Cómo se reparte el trabajo (`docs/operacion/AGENTES.md`)

- Por omisión lo hace el orquestador si cabe en ~20 min. Un agente solo si la tarea es grande **y** paralela con otra cosa útil. **Ningún agente pasa de 30 minutos**; si se demora, se avisa a Dithmar antes de la media hora.
- Antes de lanzar un agente se clasifica la tarea (clase M/I1/I2/D1/D2/D3/A/E1/E2/V/R1/R2/R3/U/T) y se le asigna rol, contexto mínimo, presupuesto y revisión. Con un solo modelo no hay escalera de precio: **escalar = detenerse y avisar** (`ESCALAR · disparador N · evidencia · lo hecho · lo que falta`); el orquestador relanza con otro rol o lo toma él. Tope: 2 escalamientos por tarea.
- El encargo se redacta con `docs/operacion/ENCARGO-PLANTILLA.md`; su primera línea es la asignación.
- **Planificar · Ejecutar · Validar:** las sesiones especialistas planifican y mandan sus órdenes **directamente al Codificador**. Cada orden trae: archivos, qué cambiar, cómo se prueba, qué cuenta como terminado (incl. el cruce de ramas, §4). El Codificador trabaja máx. 2 órdenes a la vez; si hacen falta más, obreros temporales (tope 3), cada uno en su rama y su zona, nunca dos en los mismos archivos.
- **Riesgo (lo declara quien entrega en la orden):**
  - **Bajo:** textos/pruebas/docs ya aprobados, retoques visuales aprobados, renombres, arreglos chicos sin tocar sistema. Lo valida quien lo hizo (prueba dirigida + contraprueba); el Codificador lo une sin más revisión.
  - **Medio:** lógica de pantalla/página sin tocar elevación, registro, control de servicios/procesos ni persistencia. **Una** revisión: quien lo pidió, o Auditoría por tandas. Nunca las dos.
  - **Alto:** terminar procesos, prioridad/Efficiency, servicios, HKLM/IFEO/arranque, ETW, elevación/UAC, schema de estado/reglas, dependencias nuevas. **Quien lo pidió + Auditoría.**
- **Pruebas precisas:** quien entrega corre lo que tocó y lo que lo rodea, con contraprueba. Quien revisa lee el resultado y no repite salvo duda. La batería completa (`clippy -D warnings` + `cargo test --locked`) corre **una sola vez, al cerrar la versión** (`docs/operacion/pruebas.md`).
- **Cruce de ramas temprano:** tras cada unión en una rama viva, `git merge-tree --write-tree --name-only <rama> <cada otra viva>` y contar `CONFLICT`. Si da >0, el cruce se hace en ese momento. Va en el «terminado» de la orden: `cruce: 0 conflictos con X, Y`.
- **La Auditoría solo revisa y da veredicto** (aprobado / rechazado con motivos). No corrige código. Por orden solo en riesgo alto; y **completo, una vez por versión, antes de entregar: es puerta obligatoria** para pasar a `main`.
- Las preguntas para Dithmar pasan por el orquestador. **Nadie más que el orquestador hace commit en `dev`; nadie hace push ni `--force`.**

## 4. Ramas y versiones (`docs/operacion/version-y-kit.md`)

- `main` = estable publicada (= última `vX.Y.Z` declarada por Dithmar). Solo se mueve por avance rápido desde `dev` (`git merge --ff-only dev`), a pedido de Dithmar, con etiqueta anotada sobre el commit de la versión.
- `dev` = integración. Ahí commit solo el orquestador. Ramas vivas: las de versión/integración + docs/kits que van a unirse; las de orden nacen del Codificador (rama o worktree) y mueren al unirse.
- `upstream` = `gelenmedya/hypertask` (solo lectura: nunca push). Para traer cambios: `git fetch upstream` y unir a `dev` tras clasificar — **nunca** el `merge FETCH_HEAD` a ciegas del AGENTS upstream (aquí la base congelada es v0.3.0 por decisión de Dithmar).
- Antes de empezar algo, comprobar que no está ya abierto/hecho (issues y PRs propios y, si se va a proponer arriba, de upstream también).

## 5. Código — reglas heredadas de upstream (mandan; son más estrictas)

1. **Nada espera en el hilo de la ventana.** Cada llamada al sistema (registro, procesos, archivos, COM) va en el colector (`src/collector.rs`, 1 s, hilo propio) o con `crate::blocking::run`, y la ventana solo dibuja `Snapshot`. Nada de llamadas lentas en `render` ni en handlers.
2. **Cambios a nivel sistema guardados:** lo que se escribe fuera de los archivos de HyperTask (HKLM, IFEO, Start menu, servicios) se niega a pisar un valor que no sea de HyperTask, sobrevive a moverse de carpeta versionada y se deshace desde HyperTask.
3. **Un cambio por entrega.** Sin refactors ni renombres al lado. **No correr `cargo fmt`** ni reformatear líneas no tocadas. Solo los archivos del cambio; sin planes/notas/capturas en el commit de código (van a `docs/trazabilidad/`); sin bump de versión salvo orden de versión; `Cargo.lock` solo si cambió una dependencia.
4. **Sin dependencia nueva sin el sí de Dithmar.** Nada portado de proyectos GPL/AGPL (HyperTask es MIT): se escribe desde la documentación de Windows.
5. **i18n:** todo texto por `t!("…")` (`src/text.rs`), inglés en `src/i18n_en.rs`, clave con su id FNV-1a al final de `locales/_source.json`. Nunca reserializar los locales (conservar indent y campos `"tr"`); solo agregar al final. Lo que falta en otro idioma cae a inglés: no meter inglés en archivos de otro idioma.
6. **Compila también para ARM64** (`aarch64-pc-windows-msvc`): lo x64-only lleva `cfg`.
7. **Comentarios:** el *porqué*, en inglés llano, con el número de issue si aplica. Títulos de commit: cortos, en inglés, < 72 caracteres, por el usuario, con el nº de issue. Sin atribución de IA en commits.
8. Layout: `src/collector.rs` lee el sistema; `src/win/` = todo lo de Windows; `src/app.rs` = ventana; `src/procs/`, `src/perf.rs`, `src/services.rs` = páginas; `src/look/` sigue el tema de rustyfiles; `src/state.rs` = lo que HyperTask recuerda.

## 6. Reglas sin excepción

- **Nada de datos reales en el repo:** ni rutas/nombres de procesos sensibles en capturas o informes (difuminar), ni `.env`, ni claves. Nunca imprimir el `.env`. Nada sale a un servicio externo con datos de la PC de Dithmar.
- Probar HyperTask **solo con su propia configuración** (`RUSTYFILES_CONFIG_DIR` y `HYPERTASK_CONFIG_DIR` a carpetas vacías del laboratorio): nunca leer/escribir el estado real del usuario.
- **No terminar procesos del sistema ni de Dithmar en pruebas**, sin cambios de registro fuera de una función guardada, sin pedir administrador como parte de una prueba. Solo una HyperTask a la vez: cerrar la del usuario antes de correr la del laboratorio.
- Un test que falla: correrlo también en `main` limpio; si falla ahí, decirlo y no maquillarlo.
- «Compila y los tests pasan» **no** es «funciona»: lo no probado en ventana real se declara como no verificado.

## 7. Laboratorio y entorno

- Raíz de laboratorio: `D:\HyperTask-tmp\<aaaammdd>-<rol>-<tema>\`, creada con `scripts\preparar-lab.ps1 -Rol … -Tema …` (deja acta en `docs/trazabilidad/<fase>/temporales/`). Todo lo temporal vive ahí; el acta se cierra **antes** de borrar, con la ruta literal. Nunca claves ni estado real ahí.
- Entorno: ver `.env.example` (variables del proceso; HyperTask no lee un `.env` propio). `scripts\probar.ps1` corre clippy + tests con la configuración aislada ya puesta.
- Puertos: el laboratorio no abre puertos de red propios; si una prueba los necesita, altos y libres, y se anota.

## 8. Skills

Inventario y reglas en `docs/operacion/SKILLS.md`. Las instaladas viven en `.opencode/skills/`: `constraint-driven-development`, `doubt-driven-development`, `observability-and-instrumentation`. **Nadie instala una skill ni una dependencia sin el sí de Dithmar.**

## 9. Bitácoras

Toda sesión/agente lleva bitácora en `docs/trazabilidad/<fase>/avance/<rol>.md`: primera línea `Avance: NN % - qué hace ahora` (siempre al día), luego una línea por hito `- HH:MM · NN % · hito` (hora real, nunca de memoria). Termina en `Avance: 100 % - entregado`.
