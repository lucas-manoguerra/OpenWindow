# Arquitectura general

**Estado:** propuesta arquitectónica inicial.  
**Alcance:** arquitectura lógica de alto nivel; no sustituye las especificaciones de cada subsistema.

## 1. Modelo general

OpenWindow se organizará alrededor de un microkernel y un conjunto de servidores y procesos de usuario. El microkernel ofrecerá mecanismos fundamentales de ejecución, aislamiento, comunicación y acceso controlado a recursos. Los servicios de usuario implementarán políticas y funcionalidades de mayor nivel.

La separación en capas describe responsabilidades y dependencias lógicas. No implica que cada capa deba convertirse automáticamente en un proceso independiente.

## 2. Capas lógicas

1. **Hardware y firmware:** CPU x86-64, memoria, dispositivos, firmware UEFI y tablas de plataforma.
2. **Abstracción de plataforma:** inicialización y abstracciones específicas de CPU y plataforma, incluyendo MMU, interrupciones, temporizadores y enumeración de hardware.
3. **Microkernel:** hilos, planificación, espacios de direcciones, primitivas IPC, capacidades, interrupciones y temporización esencial.
4. **Entorno de controladores:** procesos o dominios aislados que administran dispositivos mediante interfaces controladas.
5. **Servicios del sistema:** procesos, dispositivos, almacenamiento, sistemas de archivos, red, seguridad, gráficos, audio y administración de servicios.
6. **Compatibilidad y entornos de ejecución:** cargadores y bibliotecas que implementan contratos de plataformas externas, incluida la compatibilidad Windows.
7. **Aplicaciones:** aplicaciones nativas, herramientas y aplicaciones compatibles.

## 3. Responsabilidades del microkernel

El conjunto exacto de responsabilidades debe validarse en la especificación del microkernel. Como línea inicial, se consideran:

- Gestión de hilos y estados de ejecución.
- Planificación y cambio de contexto.
- Creación y administración de espacios de direcciones.
- Primitivas para mapear y proteger memoria.
- Comunicación entre procesos.
- Administración de capacidades y transferencia de autoridad.
- Entrega controlada de interrupciones y notificaciones.
- Temporizadores y mecanismos básicos de espera.
- Inicialización y coordinación de CPU.

El kernel no implementará directamente políticas de sistema de archivos, protocolos de red, interfaces gráficas ni APIs Windows. El acceso al hardware se limitará a los mecanismos imprescindibles y a las operaciones autorizadas.

## 4. Modelo de seguridad

Se propone un modelo basado en capacidades. Una capacidad representa autoridad sobre un objeto o recurso y contiene derechos explícitos. La posesión de una capacidad válida, no el conocimiento de un nombre global, determina qué operaciones puede solicitar un proceso.

El diseño detallado debe resolver creación, derivación, transferencia, revocación, delegación, derechos, generaciones de identificadores y comportamiento ante referencias obsoletas.

Las capacidades no sustituyen la validación de entradas ni el aislamiento de memoria. Cada frontera IPC debe validar tamaños, versiones, derechos y estados.

## 5. IPC

El IPC será una interfaz central del sistema. La arquitectura deberá contemplar:

- Solicitud y respuesta síncronas.
- Notificaciones y eventos asíncronos.
- Transferencia de capacidades.
- Memoria compartida para transferencias voluminosas.
- Límites de cola, cancelación y contrapresión.
- Identidad y ciclo de vida de los extremos.
- Errores definidos y comportamiento ante la terminación de un proceso.

No se fija todavía un formato binario ni una estrategia definitiva de llamadas. Se resolverán en una especificación dedicada y mediante prototipos.

## 6. Memoria

Se distinguirán las primitivas de memoria del kernel de las políticas de asignación de alto nivel.

El diseño deberá cubrir memoria física, espacios virtuales, permisos, regiones compartidas, copy-on-write, demanda de páginas, protección NX, guard pages, aleatorización de direcciones y presión de memoria. La paginación bajo demanda y la recuperación de memoria requieren coordinación explícita entre kernel y servicios; no deben atribuirse a un servicio de usuario sin definir qué operaciones privilegiadas conserva el kernel.

La configuración inicial de paginación x86-64 se documentará junto con sus límites de direccionamiento y requisitos de hardware.

## 7. Planificación

La primera implementación deberá soportar ejecución preventiva y multiprocesador. Prioridades, afinidad, balanceo de carga y contabilidad de consumo forman parte del espacio de diseño.

La política concreta de planificación, las garantías de latencia y las clases de ejecución quedan pendientes de una especificación y mediciones.

## 8. Servicios de usuario

Se identifican como dominios candidatos: administración de procesos, dispositivos, almacenamiento, sistema de archivos, red, seguridad e identidad, gráficos, audio y administración de servicios.

La distribución final de procesos se determinará según los límites de confianza, el ciclo de vida, el rendimiento y la recuperación. No se impondrá una separación artificial que genere IPC innecesario.

## 9. Controladores

El objetivo es ejecutar controladores fuera del kernel siempre que el hardware y las necesidades de rendimiento lo permitan. El modelo deberá especificar asignación de recursos, interrupciones, DMA, aislamiento mediante IOMMU cuando esté disponible, reinicio y recuperación.

Los controladores que requieran operaciones privilegiadas utilizarán interfaces acotadas y capacidades específicas.

## 10. Compatibilidad Windows

La compatibilidad será una capa de usuario desacoplada. Se investigarán el formato PE, carga de DLL, ABI x86-64, Win32, semántica NT requerida por aplicaciones, sincronización, procesos, registro, COM/RPC y subsistemas gráficos.

No se asume que cada API sea un servicio separado: algunas se implementarán como bibliotecas dentro del proceso, otras como servidores compartidos y otras mediante primitivas del sistema.

El alcance se medirá mediante una matriz de aplicaciones y pruebas de compatibilidad. La compatibilidad profesional es un objetivo de largo plazo, no una capacidad disponible en la etapa fundacional.

## 11. Plataforma inicial

La plataforma de desarrollo inicial será x86-64 en una máquina virtual con firmware UEFI. Se propone utilizar QEMU y OVMF para pruebas reproducibles, junto con dispositivos virtuales como VirtIO.

ACPI, APIC, PCI/PCIe, temporizadores y memoria virtual serán áreas de trabajo iniciales. Las versiones y perfiles concretos de hardware se documentarán en la especificación de plataforma.

## 12. Dependencias arquitectónicas

- El kernel no depende de servicios ni de la capa de compatibilidad.
- Los controladores dependen de contratos de plataforma y de interfaces controladas del kernel.
- Los servicios dependen de IPC y de bibliotecas públicas, no de estructuras internas del kernel.
- La compatibilidad depende de contratos nativos estables y no introduce requisitos Windows en el kernel.
- Las aplicaciones dependen de interfaces públicas del entorno que utilicen.

## 13. Cuestiones abiertas

Interfaz de arranque y cargador; ABI nativa y formato de ejecutables; modelo de objetos del kernel; modelo de capacidades y revocación; semántica IPC; gestión de memoria; política del planificador; aislamiento de DMA y controladores; recuperación de servicios y contratos mínimos para compatibilidad Windows.

Estas cuestiones no deben cerrarse únicamente mediante este documento. Cada decisión relevante tendrá una especificación o un registro de decisión propio.
