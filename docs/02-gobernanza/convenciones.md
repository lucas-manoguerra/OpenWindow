# Convenciones de ingeniería

## Idioma

El idioma oficial de la documentación del proyecto es el español. Las especificaciones, decisiones, incidencias y textos de revisión se redactarán en español.

Los nombres de tipos, funciones, módulos, variables, archivos de código y símbolos públicos seguirán las convenciones idiomáticas del lenguaje o herramienta utilizada. En Rust se aplicarán las convenciones habituales del ecosistema.

## Comentarios y documentación del código

Los comentarios no son un sustituto de nombres claros ni de una estructura comprensible.

1. No añadir comentarios que repitan literalmente lo que hace la instrucción siguiente.
2. Comentar cuando exista una razón no evidente: invariantes, restricciones de hardware, decisiones no obvias, riesgos de seguridad o justificación de una solución.
3. Documentar APIs públicas de Rust con Rustdoc cuando explique propósito, contratos, precondiciones, errores, seguridad o ejemplos relevantes.
4. Los bloques unsafe deben tener una justificación de seguridad suficiente para que pueda auditarse el contrato que deben mantener.
5. Los comentarios necesarios se escribirán en español.
6. Eliminar o actualizar comentarios temporales, obsoletos o que describan una implementación que ya cambió.

## Documentación técnica

Cada especificación de subsistema debe incluir, según corresponda: propósito y alcance; responsabilidades y exclusiones; modelo y componentes; interfaces y contratos; dependencias permitidas; estructuras y formatos de datos; modelo de seguridad; concurrencia y ciclo de vida; errores y recuperación; requisitos y métricas de rendimiento; estrategia de pruebas; criterios de aceptación y cuestiones abiertas.

Las afirmaciones no verificadas deben identificarse como hipótesis o propuestas.

## Estado de las decisiones

- **Confirmado:** dirección elegida explícitamente para el proyecto.
- **Propuesto:** recomendación técnica pendiente de evaluación y aprobación.
- **Pendiente:** cuestión abierta que requiere investigación o decisión.
- **Reemplazado:** decisión que dejó de ser vigente; debe enlazar a su sustituta.

## Decisiones arquitectónicas

Las decisiones con impacto transversal deben registrarse como ADR. Cada ADR debe contener contexto, problema, alternativas, decisión, consecuencias, estado y referencias relacionadas.

No se debe editar silenciosamente una decisión aceptada para cambiar su significado. Si cambia, se crea un nuevo ADR y se marca el anterior como reemplazado.

## Git y revisión

- La rama principal debe permanecer coherente.
- Los cambios se realizan en ramas de trabajo.
- Las modificaciones relevantes se integran mediante pull request.
- Los commits describen el cambio de forma breve y concreta.
- Un pull request debe explicar propósito, alcance, decisiones, pruebas realizadas y riesgos.
- No mezclar cambios arquitectónicos no relacionados en una misma entrega.

## Calidad

- No afirmar que algo está probado si no se ejecutó una prueba.
- Registrar limitaciones del entorno de prueba.
- Preferir pruebas deterministas y reproducibles.
- Medir antes de optimizar.
- Revisar límites de confianza y entradas externas en cada interfaz.
- Mantener las dependencias explícitas y justificadas.

## Licencia y dependencias externas

La licencia del proyecto aún no está definida. Antes de incorporar código o recursos externos se deberá identificar su licencia, obligaciones de atribución, compatibilidad y procedencia. No copiar código de proyectos de referencia sin una revisión de licencia.
