# OpenWindow

**OpenWindow** es un proyecto de investigación y desarrollo de un sistema operativo independiente para x86-64, construido alrededor de un microkernel escrito principalmente en Rust y orientado a la eficiencia, el aislamiento, la modularidad y la extensibilidad.

Uno de sus objetivos estratégicos es ofrecer un entorno de compatibilidad capaz de ejecutar progresivamente aplicaciones nativas del ecosistema Windows, con especial atención al software profesional.

> El proyecto se encuentra en su etapa fundacional. La arquitectura descrita contiene decisiones de dirección confirmadas y propuestas técnicas que todavía requieren especificación, prototipos y validación.

## Dirección del proyecto

| Área | Dirección |
|---|---|
| Identidad | Sistema operativo independiente |
| Arquitectura | Microkernel |
| Lenguaje principal | Rust |
| Plataforma inicial | x86-64 |
| Compatibilidad | Aplicaciones profesionales del ecosistema Windows |
| Horizonte | Desarrollo de largo plazo |
| Idioma | Español |

## Principios

- **Separación de responsabilidades:** cada componente tendrá propósito, límites y contratos explícitos.
- **Mínimo privilegio:** cada componente recibirá únicamente la autoridad y los recursos que necesita.
- **Aislamiento:** servicios y controladores se ejecutarán fuera del kernel siempre que sea viable.
- **Eficiencia medible:** las decisiones de rendimiento se validarán mediante mediciones reproducibles.
- **Evolución controlada:** las interfaces públicas se versionarán y los cambios arquitectónicos se registrarán.
- **Compatibilidad desacoplada:** el kernel no implementará ni dependerá de APIs de Windows.
- **Calidad verificable:** cada componente tendrá estrategia de pruebas y criterios de aceptación.

## Estado actual

**Hito:** 0.1 — Fundamentos del proyecto.

En esta etapa se establecen la visión, los principios, la arquitectura de alto nivel, las convenciones y la hoja de ruta. Todavía no existe una implementación del kernel.

## Documentación

- [Visión y objetivos](docs/00-proyecto/vision.md)
- [Arquitectura general](docs/01-arquitectura/arquitectura-general.md)
- [Convenciones de ingeniería](docs/02-gobernanza/convenciones.md)
- [Hoja de ruta](docs/03-plan/hoja-de-ruta.md)
- [Registro de decisiones](docs/04-decisiones/README.md)

## Estado de las decisiones

- **Confirmado:** dirección elegida explícitamente para el proyecto.
- **Propuesto:** solución recomendada que todavía debe evaluarse y aprobarse.
- **Pendiente:** cuestión que requiere investigación, prototipos o una decisión explícita.

Una propuesta no debe interpretarse como una decisión irreversible.

## Idioma y comentarios en código

La documentación oficial y los comentarios necesarios en el código se redactarán en español. No se añadirán comentarios redundantes que repitan lo que el código ya expresa. Se priorizarán nombres claros y Rustdoc para APIs públicas cuando aporte información útil.

## Licencia

La licencia del proyecto está pendiente de definición. Hasta que se incorpore una licencia explícita, no debe asumirse que el contenido puede reutilizarse, modificarse o distribuirse bajo una licencia determinada.
