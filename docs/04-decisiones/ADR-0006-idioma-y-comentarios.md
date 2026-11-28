# ADR-0006: Idioma de documentación y comentarios

- **Estado:** Confirmado
- **Fecha:** 2026-11-28
- **Ámbito:** documentación y código fuente

## Contexto

El proyecto necesita una convención uniforme que facilite la comprensión y evite comentarios redundantes.

## Decisión

La documentación oficial y los comentarios necesarios en el código se redactarán en español.

Los comentarios se utilizarán únicamente cuando aporten información que no resulte evidente del código: invariantes, decisiones no obvias, restricciones, contratos de seguridad o particularidades de hardware.

Se priorizarán nombres claros y estructuras comprensibles. Las APIs públicas de Rust utilizarán Rustdoc cuando describir sus contratos aporte valor.

## Consecuencias

- No se añadirán comentarios por rutina ni para narrar instrucciones obvias.
- Los bloques unsafe deben tener justificación de seguridad suficiente.
- Los comentarios obsoletos deben eliminarse o actualizarse.
- Los nombres de símbolos seguirán las convenciones del lenguaje y no se traducirán forzosamente.
