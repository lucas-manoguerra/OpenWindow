# Hoja de ruta

**Hito actual:** 0.1 — Fundamentos del proyecto.  
**Tipo de planificación:** secuencia de dependencias técnicas, sin fechas comprometidas.

## Hito 0.1 — Fundamentos del proyecto

Objetivo: establecer una base documental y de ingeniería coherente.

Entregables: visión y objetivos; arquitectura general; convenciones de documentación y código; registro inicial de decisiones; hoja de ruta y estructura documental.

Criterio de salida: los principios y límites de alto nivel están documentados; las decisiones pendientes están identificadas sin presentarlas como definitivas.

## Hito 0.2 — Especificaciones fundamentales

Objetivo: definir los contratos que condicionan el diseño del microkernel.

Líneas de trabajo:
- Arquitectura detallada del microkernel.
- Modelo de procesos, hilos y objetos.
- Modelo de capacidades.
- IPC y transferencia de memoria.
- Gestión de memoria y espacios de direcciones.
- Interrupciones, temporizadores y multiprocesamiento.
- Límites de privilegio y modelo de amenazas.

Criterio de salida: especificaciones revisadas, invariantes identificados, alternativas relevantes evaluadas y criterios de aceptación definidos.

## Hito 0.3 — Plataforma y cadena de herramientas

Objetivo: disponer de un entorno de desarrollo reproducible.

Líneas de trabajo: selección del mecanismo de arranque; toolchain Rust y configuración no_std; objetivo de compilación x86-64; QEMU y OVMF; depuración y símbolos; integración continua y pruebas automatizadas.

Criterio de salida: una compilación mínima reproducible y un procedimiento documentado para ejecutar y depurar el artefacto inicial.

## Hito 1 — Arranque y base del kernel

Entrada desde el cargador; estado de CPU y tablas de descriptores; excepciones e interrupciones iniciales; consola de diagnóstico; mapa de memoria y asignación inicial; inicialización de CPU adicionales.

Criterio de salida: arranque repetible en la máquina virtual objetivo y diagnóstico de fallos básicos.

## Hito 2 — Núcleo microkernel

Hilos y cambio de contexto; planificador preventivo; espacios de direcciones; primitivas IPC; capacidades; temporizadores y entrega de interrupciones; soporte SMP.

Criterio de salida: pruebas de aislamiento, concurrencia, comunicación y seguridad de las primitivas.

## Hito 3 — Espacio de usuario

Cargador de ejecutables nativos; runtime inicial; administrador de servicios; bibliotecas básicas; contratos de llamadas al sistema.

Criterio de salida: iniciar, comunicar, supervisar y terminar procesos de usuario de forma controlada.

## Hito 4 — Dispositivos y entrada/salida

Enumeración PCI; controladores virtuales; VirtIO; almacenamiento y sistema de archivos; red; DMA e IOMMU cuando estén disponibles.

Criterio de salida: operaciones de entrada/salida verificables y fallos de controlador contenidos según el modelo definido.

## Hito 5 — Plataforma nativa

Shell y terminal; gestión de usuarios y seguridad; gráficos y ventanas; audio; instalación, actualización y diagnóstico.

Criterio de salida: experiencia nativa básica documentada y pruebas de integración de servicios.

## Hito 6 — Compatibilidad Windows

Cargador PE; carga y resolución de DLL; ABI y convenciones de llamada x86-64; Win32 y subconjunto NT requerido; procesos, hilos y sincronización; archivos, registro y servicios; gráficos, multimedia y COM/RPC según prioridades.

Criterio de salida: matriz de aplicaciones de referencia con resultados repetibles, fallos clasificados y alcance de compatibilidad publicado.

## Hito 7 — Preparación para producción

Endurecimiento de seguridad; pruebas de estrés y fuzzing; observabilidad y diagnóstico; recuperación y actualización segura; auditoría de dependencias y licencias; rendimiento y regresiones; documentación de operación y distribución.

Criterio de salida: requisitos de calidad definidos y verificados para una versión objetivo.

## Regla de planificación

Los hitos no son promesas de calendario ni implican que cada etapa se complete de forma estrictamente lineal. Las investigaciones de compatibilidad, seguridad y arquitectura pueden ejecutarse en paralelo cuando no comprometan la estabilidad de los contratos fundamentales.
