# Registro de decisiones arquitectónicas

Este directorio conserva las decisiones que afectan de forma relevante a la arquitectura, la implementación o la evolución de OpenWindow.

## Estados

- **Confirmado:** dirección elegida explícitamente por el responsable del proyecto.
- **Propuesto:** recomendación técnica que todavía necesita revisión y aprobación.
- **Pendiente:** requiere investigación, prototipo o decisión.
- **Reemplazado:** ya no está vigente y debe apuntar a la decisión que la sustituye.

## Decisiones iniciales

| Identificador | Tema | Estado |
|---|---|---|
| ADR-0001 | Dirección general del proyecto | Confirmado |
| ADR-0002 | Microkernel como arquitectura | Confirmado |
| ADR-0003 | Rust como lenguaje principal | Confirmado |
| ADR-0004 | Plataforma inicial x86-64 | Confirmado |
| ADR-0005 | Compatibilidad con aplicaciones Windows profesionales | Confirmado como objetivo |
| ADR-0006 | Idioma y comentarios | Confirmado |

Las decisiones técnicas de detalle —arranque, IPC, memoria, scheduler, capacidades, ABI y controladores— permanecen abiertas y se documentarán a medida que se evalúen.
