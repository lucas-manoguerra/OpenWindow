# ADR-0003: Rust como lenguaje principal

- **Estado:** Confirmado
- **Fecha:** 2026-11-28
- **Ámbito:** tecnología

## Contexto

El kernel y los servicios requieren control de bajo nivel, concurrencia, interoperabilidad con hardware y herramientas que ayuden a reducir errores de memoria.

## Decisión

Rust será el lenguaje principal de implementación. El kernel utilizará las capacidades no_std cuando corresponda. El uso de unsafe se limitará a fronteras que requieran operaciones privilegiadas, acceso a hardware o contratos que el compilador no pueda verificar.

Se permite ensamblador x86-64 para operaciones arquitectónicas específicas.

## Consecuencias

- El diseño debe considerar las limitaciones del ecosistema Rust para objetivos personalizados y entornos sin sistema operativo.
- Las abstracciones seguras deben encapsular operaciones unsafe.
- Las invariantes de seguridad de bloques unsafe deben documentarse.
- Las APIs públicas de bibliotecas podrán documentarse mediante Rustdoc.
- La interoperabilidad con componentes externos se evaluará caso por caso.

## Cuestiones abiertas

Versión mínima de Rust; objetivo de compilación y target JSON; estrategia de asignador global y runtime; gestión de panic y abort; uso y auditoría de dependencias externas.
