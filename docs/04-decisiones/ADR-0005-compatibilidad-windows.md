# ADR-0005: Compatibilidad con aplicaciones Windows profesionales

- **Estado:** Confirmado como objetivo; estrategia técnica pendiente
- **Fecha:** 2026-11-28
- **Ámbito:** compatibilidad y entorno de ejecución

## Contexto

OpenWindow es independiente de Windows, pero busca ofrecer compatibilidad progresiva con aplicaciones del ecosistema Windows, especialmente software profesional.

## Decisión

La compatibilidad se desarrollará como un subsistema desacoplado del microkernel. La prioridad será la ejecución de aplicaciones x86-64 y la implementación progresiva de los contratos que requieran las aplicaciones objetivo.

Se estudiarán proyectos existentes, especificaciones públicas y suites de pruebas. La reutilización de código externo requerirá revisión de licencias y compatibilidad técnica.

## Consecuencias

- El kernel no dependerá de APIs Windows.
- Las decisiones tempranas sobre procesos, memoria, excepciones, sincronización, objetos y ABI deberán considerar las necesidades de compatibilidad.
- La compatibilidad se gestionará mediante una matriz de aplicaciones y pruebas.
- No se promete compatibilidad universal ni soporte de controladores Windows.

## Cuestiones abiertas

Aplicaciones profesionales de referencia; subconjunto inicial de Win32 y NT; formato de procesos y DLL; dependencias de runtime; gráficos, multimedia, COM y RPC; estrategia de pruebas y criterios de compatibilidad.
