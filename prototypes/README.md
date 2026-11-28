# Prototipos experimentales

Esta carpeta reúne experimentos técnicos pequeños e independientes realizados durante el desarrollo de OpenWindow.

Los prototipos sirven para investigar conceptos, comparar alternativas, validar hipótesis y conservar evidencia reproducible. No forman parte automáticamente del sistema operativo principal.

## Reglas

1. Cada prototipo debe tener un objetivo y un alcance acotados.
2. La documentación, los nombres descriptivos y los mensajes de prueba estarán en español.
3. Cada experimento debe explicar cómo reproducir sus pruebas y qué resultados obtuvo.
4. Se conservarán también los resultados negativos y las limitaciones encontradas.
5. Ningún código experimental se incorporará al proyecto principal sin una revisión y una decisión explícita.
6. Los prototipos no modifican por sí mismos las decisiones arquitectónicas registradas en la documentación principal.

## Índice

| Identificador | Prototipo | Objetivo | Estado |
|---|---|---|---|
| P001 | [Arranque mínimo del kernel](P001-kernel-boot/README.md) | Comprobar la transferencia de control desde el cargador hasta un kernel mínimo en Rust | En desarrollo |

## Ciclo de vida

Cada prototipo seguirá, como mínimo, estas etapas:

- **Planificado:** objetivo definido, trabajo aún no iniciado.
- **En desarrollo:** implementación y pruebas en curso.
- **Validado:** se cumplieron los criterios de aceptación documentados.
- **Cerrado:** experimento finalizado, con conclusiones registradas.
- **Descartado:** alternativa no adoptada; se conserva la evidencia y el motivo.

Un prototipo validado demuestra únicamente lo que indican sus pruebas. No implica que su implementación esté lista para producción ni que deba integrarse en OpenWindow.
