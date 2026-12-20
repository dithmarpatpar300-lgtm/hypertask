# Estado para retomar · HyperTask

**Al abrir una sesión:** leer este archivo y decirle a Dithmar qué cambió y qué falta (AGENTS §2).

## Vigente (2026-12-20)

- **Proyecto levantado.** Fork: `dithmarpatpar300-lgtm/hypertask` ← `gelenmedya/hypertask`. Remotos aquí: `origin` = fork (push), `upstream` = original (solo lectura).
- **Línea base: v0.3.0** (`132f299`), la última release estable de upstream. `main` = `dev` = ese commit al levantar.
- **Metodología instalada** (desde Registro HIS, adaptada): `AGENTS.md` (reescrito: reglas upstream §5 + operación §1–4, 6–9), `docs/operacion/` (AGENTES, flujo, priorización, pruebas, skills, encargos, versión-kit, muse-ember), agentes en `.opencode/agent/` (7 roles, todos Muse-Ember 1.1), skills en `.opencode/skills/` (3, adaptadas), `.env.example`, `scripts/preparar-lab.ps1` y `scripts/probar.ps1`, laboratorio en `D:\HyperTask-tmp\`.
- **Verificado al levantar:** fork creado y clonado, `dev` creado y subido, etiqueta `v0.3.0` presente en el fork. Batería (`probar.ps1`) **no verificada**: al levantar se intentó y quedó colgada >40 min en `Updating git repository` de las dependencias (cargo sin avance, se cortó a mano; también con `--offline` faltan los checkouts de `rustyfiles`). **Blindado el mismo día:** `probar.ps1` ahora corre cada cargo con tope y mata el árbol al pasarlo (probado: corte limpio a los 5 s; `-Offline` falla en 2 s), así que ya no puede colgarse. La batería corre como línea base en la primera tarea, con red disponible. **Reintento 2026-12-20 (tarde):** el `fetch` volvió a cortarse limpio a los 180 s en `Updating git repository …/rustyfiles` (el anti-cuelgue funcionó); no hay `hypertask.exe` en `target/`. Ojo: había **otro** `cargo build` ajeno corriendo en la PC desde las 17:55 — posible contención de locks de cargo; no se tocó. Hasta que un `fetch` + build cierren, el proyecto está listo para *trabajar* sobre `dev`, pero **no compilado ni verificado**: no declararlo «estable y seguro» a nivel local, solo como base = release v0.3.0 de upstream.

- **Build destrabado (2026-12-20 tarde):** nightly instalado; `cargo test --locked` compila y corre (409 pasan; 1 flake preexistente en `win::icons` que pasa en solitario), `cargo build --release` OK (`hypertask.exe` 38,9 MB). Clippy: 4 errores preexistentes de upstream, ninguno en código nuestro. La batería sigue siendo `scripts\probar.ps1` con `$env:RUSTUP_TOOLCHAIN='nightly-x86_64-pc-windows-msvc'`. Detalle: F3 `02-implementacion-tanda1.md` (addendum).
- **F3 en curso (`experimental`):** tanda 1 CPU/Disk/Network implementada (subline en overview, insignia de salud, detalle en dos columnas). Pendiente: verificación visual en ventana; siguientes tandas según `01-propuesta-performance.md` y backlog GPU `03-gpu-rescate-gputaskman.md`.

## Qué falta / siguiente paso

1. Primera tarea de código sobre `dev` (una orden al Codificador, con su clase y riesgo declarados).
2. Antes de trabajar algo con nombre propio: revisar issues/PRs del fork y de upstream (`gh pr list`) para no duplicar.
3. Correr `scripts\probar.ps1` como línea base verde de `dev` al empezar lo primero.

## Cómo se trabaja desde aquí

`AGENTS.md` manda. En corto: el orquestador clasifica y reparte; las sesiones especialistas planifican; el **Codificador** es el único que escribe código; la **Auditoría** valida por riesgo y al cierre de versión es puerta obligatoria hacia `main`; commit solo el orquestador, en `dev`; `main` solo por avance rápido a pedido de Dithmar.
