# Visión y objetivos

## Propósito

OpenWindow busca construir un sistema operativo de propósito general, independiente de Windows, para plataformas x86-64. Su arquitectura se basará en un microkernel desarrollado principalmente en Rust, con servicios aislados y contratos explícitos entre componentes.

El proyecto combinará una base nativa con un entorno de compatibilidad progresiva para aplicaciones del ecosistema Windows, priorizando herramientas y software profesional.

## Objetivos

1. Construir un microkernel x86-64 en Rust.
2. Proporcionar aislamiento entre procesos, servicios y controladores.
3. Diseñar IPC con transferencia controlada de capacidades y memoria.
4. Gestionar CPU, memoria y dispositivos con políticas observables y medibles.
5. Establecer interfaces estables, versionadas y documentadas.
6. Crear una plataforma nativa con servicios básicos y herramientas propias.
7. Desarrollar compatibilidad progresiva con aplicaciones Windows de 64 bits.
8. Mantener una base de código modular, testeable y preparada para evolucionar.

## No objetivos iniciales

- Reproducir internamente la arquitectura de Windows NT.
- Prometer compatibilidad universal con aplicaciones Windows.
- Soportar múltiples arquitecturas de CPU desde la primera versión.
- Implementar todos los controladores físicos al comienzo.
- Optimizar sin mediciones representativas.
- Crear un proceso independiente para cada abstracción pequeña cuando el coste de comunicación no lo justifique.

## Principios

### Mecanismos y políticas
El kernel ofrecerá mecanismos mínimos. Las políticas de alto nivel pertenecerán a servicios de usuario cuando sea viable.

### Mínimo privilegio
La autoridad sobre recursos se concede explícitamente. Conocer un identificador o una dirección no debe equivaler a tener permiso de acceso.

### Fallos contenidos
El fallo de un servicio no debe implicar automáticamente el fallo del kernel ni de servicios no relacionados. La recuperación debe diseñarse según las garantías y el estado que gestione cada servicio.

### Simplicidad deliberada
Cada límite de módulo o proceso debe aportar aislamiento, claridad, capacidad de evolución o una ventaja medible.

### Compatibilidad por contratos
Las aplicaciones Windows interactuarán con una capa de compatibilidad que traduzca sus expectativas a servicios nativos. Las particularidades de Windows no deben filtrarse a las interfaces generales del sistema.

### Rendimiento verificable
Las decisiones de rendimiento deben acompañarse de métricas, escenarios de prueba y resultados reproducibles. No se fijarán objetivos numéricos sin una plataforma de referencia.

## Criterios de éxito a largo plazo

- Arranque reproducible en una plataforma x86-64 documentada.
- Aislamiento efectivo entre procesos y servicios.
- IPC seguro y medible.
- Servicios esenciales operativos fuera del kernel.
- Gestión de fallos y recursos observable.
- Entorno nativo utilizable.
- Suite de compatibilidad con resultados verificables.
- Documentación suficiente para incorporar nuevos colaboradores.
