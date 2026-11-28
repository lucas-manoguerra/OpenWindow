# ADR-0001: Dirección general del proyecto

- **Estado:** Confirmado
- **Fecha:** 2026-11-28
- **Ámbito:** visión y alcance

## Contexto

OpenWindow necesita una dirección explícita para orientar la arquitectura, priorizar el trabajo y evaluar decisiones futuras.

## Decisión

OpenWindow será un sistema operativo independiente, con desarrollo de largo plazo y plataforma inicial x86-64. Su objetivo estratégico incluye ejecutar progresivamente aplicaciones del ecosistema Windows, con prioridad en software profesional.

## Consecuencias

- La arquitectura interna no debe depender de Windows.
- La compatibilidad se implementará como un entorno desacoplado.
- La compatibilidad se medirá por aplicaciones y pruebas, no por declaraciones generales.
- El soporte inicial se concentra en x86-64.
- El alcance se prioriza por etapas y no se promete compatibilidad universal.

Esta decisión no determina la lista exacta de aplicaciones compatibles, APIs implementadas, plazos ni mecanismos concretos de interoperabilidad.
