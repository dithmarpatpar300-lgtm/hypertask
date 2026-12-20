# Flujo de trabajo · HyperTask

Resumen operativo (las reglas que mandan están en `AGENTS.md`). Adaptado de Registro HIS.

## Ciclo de una orden

```text
Dithmar pide → el orquestador clasifica (clase, riesgo) y redacta el encargo
  → la sesión especialista PLANIFICA (diseño cerrado u orden)
  → el CODIFICADOR ejecuta (rama/worktree por orden; máx. 2 a la vez)
  → quien pidió, o la AUDITORÍA según riesgo, VALIDA (veredicto, sin corregir)
  → si rechaza: vuelve al Codificador · si aprueba: el orquestador lo integra en dev
```

## Reglas de uso (§ numeración de AGENTS.md)

- **Planificar · Ejecutar · Validar (§3):** nadie más que el Codificador escribe código; la Auditoría no corrige; el orquestador controla y desempata.
- **Cruce temprano (§3):** tras cada unión, `git merge-tree` contra cada rama viva; el resultado va en el «terminado» de la orden.
- **Laboratorio (§7):** todo lo temporal en `D:\HyperTask-tmp\…` con acta cerrada antes de borrar. Carpeta sin acta cerrada = hueco que se avisa.
- **Bitácora (§9):** `Avance: NN %` siempre al día en `docs/trazabilidad/<fase>/avance/<rol>.md`.
- **Cierre de versión:** informe en `docs/trazabilidad/<fase>/NN-release-x.y.z.md` (qué cambió, pruebas con cifras, paquete con huellas, ensayo y veredicto, lo no verificado, lo aprendido), `ESTADO-para-retomar.md` al día, commit en `dev` por el orquestador y la batería completa corrida una sola vez por el ensayador.
