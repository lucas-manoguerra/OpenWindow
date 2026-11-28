# ADR-0002: Microkernel como arquitectura

- **Estado:** Confirmado
- **Fecha:** 2026-11-28
- **Ámbito:** arquitectura del sistema

## Contexto

El proyecto requiere modularidad, aislamiento, responsabilidades delimitadas y evolución independiente de los servicios.

## Decisión

La arquitectura del sistema se basará en un microkernel. Los mecanismos esenciales de ejecución, aislamiento, IPC y acceso controlado a recursos residirán en el kernel. Los servicios de alto nivel se ejecutarán en espacio de usuario cuando sea técnicamente viable.

## Consecuencias

- Las interfaces IPC y el modelo de capacidades son elementos arquitectónicos críticos.
- La separación de procesos debe justificarse por límites de confianza, ciclo de vida y coste de comunicación.
- Los controladores se aislarán fuera del kernel siempre que sea posible.
- El rendimiento de IPC y los cambios de contexto deben medirse.
- La frontera exacta del kernel requiere una especificación detallada.

Se identificaron arquitecturas monolíticas modulares e híbridas como alternativas. La dirección elegida es microkernel; la evaluación de mecanismos concretos continúa abierta.
