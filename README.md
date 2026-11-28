Perfecto. Ahora sí tenemos una dirección arquitectónica bastante definida.

Voy a tratar este proyecto como un desarrollo de ingeniería de sistemas de largo plazo, no como un ejercicio de programación ni como un kernel experimental que simplemente consiga arrancar.

Hay seis decisiones que pasan a ser nuestros puntos de partida:

# **Architecture baseline**

Definido

IDENTIDAD

**Sistema independiente**

KERNEL

**Microkernel**

LENGUAJE

**Rust**

COMPATIBILIDAD

**Windows profesional**

PLATAFORMA

**x86-64**

HORIZONTE

**Largo plazo**

Mi primera decisión de arquitectura será esta:

**El sistema operativo no debe conocer Windows. La capa de compatibilidad debe conocer Windows y traducir sus expectativas hacia los servicios nativos de nuestro sistema.**

Es una distinción fundamental. Nos permitirá desarrollar un sistema operativo independiente sin convertir su núcleo en una réplica de Windows NT.

# **Documento maestro de arquitectura — v0.1**

PROYECTO · ARQUITECTURA FUNDACIONAL · BORRADOR DE INGENIERÍA

## **1. Visión arquitectónica**

Nuestro objetivo será construir un sistema operativo de propósito general, de arquitectura microkernel, que proporcione:

- Aislamiento estricto entre componentes.
- Gestión eficiente de recursos.
- Servicios del sistema ejecutados fuera del kernel cuando sea viable.
- Interfaces estables y versionadas.
- Controladores aislados.
- Compatibilidad progresiva con el ecosistema Windows.
- Una plataforma nativa para desarrollar aplicaciones propias.
- Capacidad de evolución sin romper los subsistemas existentes.

No vamos a perseguir una arquitectura compleja por el simple hecho de ser elegante. Cada abstracción debe justificar su existencia.

## **2. Principio rector: mínimo privilegio**

El kernel tendrá la menor cantidad posible de responsabilidades.

Su función será proporcionar mecanismos fundamentales de ejecución, aislamiento y comunicación.

No debería encargarse directamente de:

- Gestionar políticas de red.
- Interpretar formatos de archivos.
- Ejecutar servicios de usuario.
- Administrar interfaces gráficas.
- Implementar APIs Windows.
- Gestionar políticas de permisos de aplicaciones.

Estas responsabilidades pertenecerán a servicios independientes.

## **3. Arquitectura general del sistema**

Propongo dividir el sistema en siete grandes capas arquitectónicas.

**LAYER 7 — APPLICATION ECOSYSTEM**

Aplicaciones nativas · Aplicaciones Windows · Herramientas

**LAYER 6 — COMPATIBILITY & RUNTIME**

Win32 · NT Compatibility · PE Loader · DLL · Runtime

**LAYER 5 — USER SPACE SERVICES**

Filesystem · Networking · Graphics · Security · Device Services

**LAYER 4 — DRIVER ENVIRONMENT**

Driver Hosts · PCI · USB · Storage · Audio · GPU

**LAYER 3 — MICROKERNEL**

IPC · Scheduler · Address Spaces · Threads · Capabilities · Interrupts

**LAYER 2 — HARDWARE ABSTRACTION**

CPU · MMU · APIC · Timers · IOMMU · Platform Abstraction

**LAYER 1 — HARDWARE**

x86-64 · RAM · PCIe · Dispositivos · Firmware UEFI

Arquitectura lógica. Los límites de privilegio y los canales de comunicación se definirán con precisión en las especificaciones de cada subsistema.

Hay algo importante: las capas no serán necesariamente procesos independientes. Algunas contienen múltiples procesos, servidores y bibliotecas. La separación representa responsabilidades y contratos, no una obligación de crear un proceso por cada pequeña funcionalidad.

### **3.1. Microkernel**

Decisión arquitectónica propuesta

El microkernel será el corazón del sistema.

Sus responsabilidades:

| Componente        | Responsabilidad                      |
| ----------------- | ------------------------------------ |
| Scheduler         | Planificación de hilos               |
| IPC               | Comunicación entre procesos          |
| Memory Core       | Espacios virtuales y mapeos          |
| Capability System | Autoridad sobre recursos             |
| Thread Manager    | Creación y terminación de hilos      |
| Interrupt Core    | Enrutamiento de interrupciones       |
| Time Management   | Temporizadores y reloj               |
| CPU Management    | Inicialización y coordinación de CPU |

No incorporaremos un filesystem, una pila TCP/IP ni controladores complejos dentro del kernel.

**Decisión importante:** usaremos un modelo de capacidades (*capability-based security*).

Un proceso no podrá acceder a un recurso simplemente porque conoce su dirección o su nombre. Necesitará disponer de una capacidad válida que le otorgue los derechos correspondientes.

Por ejemplo:

- Un servidor de almacenamiento recibe capacidades para determinados dispositivos.
- Un proceso recibe capacidades para acceder a determinados archivos.
- Un driver recibe capacidades de acceso a los recursos de hardware que administra.
- Un servidor gráfico recibe capacidades sobre sus superficies y canales de comunicación.

Esto nos permitirá diseñar un modelo de seguridad uniforme.

### **3.2. Comunicación entre procesos (IPC)**

IPC será uno de los subsistemas más importantes de toda la arquitectura.

Propongo implementar:

1. Mensajes síncronos para solicitudes y respuestas.
2. Mensajes asíncronos para notificaciones y eventos.
3. Transferencia de capacidades entre procesos.
4. Transferencia de memoria compartida para cargas de trabajo intensivas.
5. Mecanismos de notificación de interrupciones.
6. Colas y mecanismos de backpressure para evitar saturación.

No queremos que cada servicio implemente su propio protocolo de comunicación.

Definiremos un sistema común de IPC, con contratos tipados, versionados y documentados.

Además, evitaremos realizar copias innecesarias de datos. El paso de grandes bloques de memoria podrá utilizar páginas compartidas con permisos controlados.

### **3.3. Gestión de memoria**

Separaremos tres responsabilidades:

- **Physical Memory Manager:** administración de páginas de RAM.
- **Virtual Memory Manager:** espacios de direcciones y mapeos.
- **User Memory Services:** políticas de asignación de memoria y recursos para aplicaciones.

El kernel gestionará las primitivas de memoria y los permisos de mapeo. Los servicios de usuario podrán proporcionar políticas de asignación más avanzadas.

Desde el principio tendremos que considerar:

- Demand paging.
- Copy-on-write.
- Memory mapping.
- Shared memory.
- Guard pages.
- ASLR.
- Protección NX.
- NUMA como futura extensión.
- Recuperación ante presión de memoria.

### **3.4. Scheduler**

Quiero evitar diseñar un scheduler que termine convirtiéndose en un cuello de botella.

La arquitectura inicial debería permitir:

- Multicore y SMP.
- Prioridades de ejecución.
- Afinidad de CPU.
- Balanceo de carga.
- Planificación por clases.
- Temporizadores de alta resolución.
- Contabilidad de CPU por proceso.
- Aislamiento de tareas críticas.

Mi propuesta es comenzar con un scheduler preventivo de prioridades, con colas por CPU y balanceo de carga entre procesadores.

Posteriormente podremos incorporar clases especializadas para tareas interactivas, servicios del sistema y cargas de tiempo real.

## **4. Los servicios del sistema**

Esta será la verdadera plataforma de nuestro sistema operativo.

El microkernel proporcionará mecanismos. Los servicios implementarán políticas y funcionalidades.

Propongo la siguiente distribución:

**System Services**

PROCESOS INDEPENDIENTES EN USER SPACE

**01**

**Process Service**

Supervisión y administración de procesos

**02**

**Memory Policy Service**

Políticas de asignación y memoria virtual avanzada

**03**

**Device Manager**

Descubrimiento, enumeración y administración de dispositivos

**04**

**Storage Service**

Administración de volúmenes y dispositivos de almacenamiento

**05**

**Filesystem Service**

VFS, archivos, directorios y permisos

**06**

**Network Service**

TCP/IP, sockets y protocolos

**07**

**Security Service**

Identidad, autorización y políticas

**08**

**Graphics Service**

Composición, superficies y ventanas

**09**

**Audio Service**

Mezcla, dispositivos y procesamiento de audio

**10**

**Service Manager**

Inicio, supervisión y recuperación de servicios

Cada servicio tendrá:

- Una interfaz pública.
- Un protocolo IPC.
- Una política de seguridad.
- Un ciclo de vida.
- Un mecanismo de recuperación.
- Pruebas unitarias y de integración.

Por ejemplo, si el servicio de audio se bloquea, no debería provocar la caída del kernel ni del sistema de archivos.

Esto es precisamente una de las grandes ventajas de nuestra arquitectura.

## **5. La compatibilidad con Windows**

Esta es una de las áreas que más atención merece.

No vamos a implementar un simple emulador de llamadas Windows. Vamos a diseñar un entorno de ejecución compatible, que progresivamente reproduzca los contratos que esperan las aplicaciones.

## **Windows Compatibility Subsystem**

**Windows Applications**

EXE · DLL · Software profesional

**Windows Runtime Environment**

PE/COFF Loader

DLL Loader

Win32 API

NT API

Registry Compatibility

Windows Synchronization

Process & Thread Model

COM / RPC

**Native OS Runtime**

Procesos · Memoria · IPC · Filesystem · Graphics · Networking

### **Subsistemas de compatibilidad**

Los dividiría en los siguientes módulos:

| Módulo                 | Función                               |
| ---------------------- | ------------------------------------- |
| PE Loader              | Cargar ejecutables Windows            |
| DLL Runtime            | Carga y resolución de bibliotecas     |
| Win32 API              | Implementación de APIs de usuario     |
| NT Compatibility       | Semántica de objetos y operaciones NT |
| Registry               | Compatibilidad con el registro        |
| Synchronization        | Mutex, eventos, semáforos y esperas   |
| COM/RPC                | Infraestructura de componentes        |
| Graphics Compatibility | APIs gráficas                         |
| Runtime Libraries      | Entornos y bibliotecas requeridos     |

Una precisión fundamental: no todas estas interfaces serán servicios separados. Algunas necesitarán bibliotecas en el espacio de cada proceso, otras servidores compartidos y otras operaciones del sistema.

También necesitaremos definir cómo se ejecutarán las aplicaciones Windows que contienen código nativo x86-64. En nuestro hardware inicial no necesitaremos emulación de CPU para aplicaciones x86-64 convencionales, pero sí implementar correctamente su ABI, formato ejecutable, memoria, excepciones y convenciones de llamada.

**Mi recomendación:** estudiar Wine y ReactOS como referencias técnicas, no como dependencias obligatorias. Podremos reutilizar componentes únicamente cuando sus licencias, arquitectura y compatibilidad con nuestros objetivos lo permitan.

### **Una estrategia de compatibilidad realista**

No intentaremos soportar todo desde el primer momento.

1. Ejecutables PE básicos.
2. Bibliotecas DLL y carga dinámica.
3. Win32 fundamental.
4. Procesos, hilos y sincronización.
5. Archivos y registro.
6. Aplicaciones de escritorio.
7. Gráficos, audio y multimedia.
8. COM, RPC y dependencias profesionales.
9. Aplicaciones profesionales complejas.

La compatibilidad será medida con una suite de pruebas, no con afirmaciones subjetivas.

## **6. Plataforma tecnológica**

Ahora debemos elegir cómo construiremos realmente este sistema.

### **Lenguaje principal: Rust**

Mi propuesta es Rust como lenguaje principal para el kernel y los servicios.

No obstante, hay una consideración técnica: necesitaremos código de bajo nivel para interactuar con el hardware.

Utilizaremos:

- Rust `no_std` para el kernel.
- `unsafe` encapsulado y auditado para operaciones privilegiadas.
- Ensamblador x86-64 para las transiciones y operaciones arquitectónicas necesarias.
- Rust para drivers, servidores y servicios.
- Interfaces ABI estables para interoperabilidad.

No necesitamos introducir C como lenguaje principal, aunque será conveniente estudiar interoperabilidad con bibliotecas externas cuando la compatibilidad Windows lo requiera.

### **Plataforma inicial**

[BIOS RTC를 설정하여 자동으로 컴퓨터 켜기(ASUS)](https://images.openai.com/static-rsc-4/jljC4e998vEZ2c5dSu21nFGOUycWgcossTivsswGG9Z5eqGl76zlqGPRgiD2gpkkdPI7kmaY-L2LKZnA7meq-pjP-qBUP-1bkORK7LYW8p_eRKQInpVSb5NKKz5JYuX4okA1QGZAcq6bGLuC1Vl4F5BLadTbJa2QZauXpCqegVM?purpose=inline)

**UEFI x86-64**

Plataforma de arranque inicial

Firmware moderno, tabla ACPI y arranque de 64 bits.

[Google](https://images.openai.com/static-rsc-4/M70c_1gKSQsXlErn2R4NUI068bI0AF2hIRUakDQYYh_ShLlGa4DmOKFknWalCzUlGEjdBM6t7MaDvx8so2dV7ieaW91CuHeM8TZ46AzoVP5-gWD_dUz96_ZoEYh8XEWpedxB3IjUz80agRuXw6i9HqRQblaLfp1ATRlJRSQBejw?purpose=inline)

**QEMU + OVMF**

Entorno de desarrollo y validación

Máquinas virtuales reproducibles y depuración temprana.

[(PDF) Virtual Interrupt Handling to Reduce CPU Overhead in I/O Virtualization - Concise Draft](https://images.openai.com/static-rsc-4/4d9g_z-ydO-Xt7dT8exovHvbcPM3Jn0sF10ybzUuNHkG3RhNOQj1GpzuSCOgnhuH-BXo4hHL3BB0bqbGf4m7R_HylvkO_o1-GrBQcBY4GX0nD1rkSJvlGwixQNAPsL8E-AoT5zmzzgvhMdefFME3tS2JZYdGr1pIxmsgW2uTy6g?purpose=inline)

**VirtIO**

Primer ecosistema de dispositivos

Almacenamiento, red y dispositivos virtualizados.

Esto nos permitirá desarrollar sin depender de un equipo físico concreto.

La primera plataforma de hardware será una máquina virtual x86-64 con:

- UEFI.
- APIC.
- ACPI.
- Memoria virtual de 4 niveles inicialmente.
- PCI/PCIe.
- Temporizadores.
- Dispositivos VirtIO.

Más adelante incorporaremos hardware físico y dispositivos reales.

## **7. Organización del código fuente**

Aquí quiero ser especialmente estricto.

No quiero un repositorio con cientos de archivos donde las responsabilidades terminen mezclándose. Tampoco quiero dividir cada pequeña función en un proyecto independiente.

Mi propuesta es un monorepo organizado por dominios arquitectónicos.

```
project-root/
│
├── docs/
│   ├── vision/
│   ├── architecture/
│   ├── adr/
│   ├── specifications/
│   ├── security/
│   └── compatibility/
│
├── boot/
│   ├── uefi/
│   └── boot-manager/
│
├── kernel/
│   ├── core/
│   ├── arch/
│   │   └── x86_64/
│   ├── memory/
│   ├── scheduler/
│   ├── ipc/
│   ├── capabilities/
│   ├── interrupts/
│   └── synchronization/
│
├── platform/
│   ├── acpi/
│   ├── apic/
│   ├── pci/
│   └── timers/
│
├── drivers/
│   ├── virtio/
│   ├── storage/
│   ├── network/
│   ├── usb/
│   ├── graphics/
│   └── audio/
│
├── services/
│   ├── process/
│   ├── device-manager/
│   ├── storage/
│   ├── filesystem/
│   ├── networking/
│   ├── security/
│   ├── graphics/
│   └── service-manager/
│
├── compatibility/
│   └── windows/
│       ├── pe-loader/
│       ├── dll-loader/
│       ├── win32/
│       ├── nt/
│       ├── registry/
│       ├── com/
│       └── runtime/
│
├── libraries/
│   ├── system/
│   ├── ipc/
│   ├── runtime/
│   └── collections/
│
├── applications/
│   ├── shell/
│   ├── terminal/
│   └── system-tools/
│
├── tests/
│   ├── unit/
│   ├── integration/
│   ├── kernel/
│   ├── compatibility/
│   └── benchmarks/
│
├── tools/
│   ├── build/
│   ├── debugger/
│   ├── image-builder/
│   └── diagnostics/
│
├── Cargo.toml
├── Cargo.lock
└── README.md
```

Esta es una estructura lógica inicial, no una obligación de crear todos estos crates inmediatamente.

### **Reglas de dependencias**

Quiero establecer una política arquitectónica desde el primer día:

| Componente    | Puede depender de                                 |
| ------------- | ------------------------------------------------- |
| Kernel Core   | Primitivas internas y arquitectura                |
| Drivers       | Interfaces del kernel y contratos de dispositivos |
| Servicios     | IPC, bibliotecas y contratos del sistema          |
| Compatibility | Servicios y APIs nativas                          |
| Aplicaciones  | Bibliotecas públicas del sistema                  |

Nunca permitiremos que una dependencia de alto nivel obligue a introducir una dependencia inversa dentro del kernel.

Por ejemplo, `kernel/core` jamás importará `compatibility/windows`.

Además, crearemos un catálogo de interfaces públicas y una política de versionado para que un cambio interno no obligue a modificar todos los consumidores.

## **8. Gestión de recursos: una característica diferenciadora**

No quiero que la eficiencia sea simplemente una característica del scheduler.

Quiero que sea una propiedad transversal de todo el sistema.

Para ello, cada subsistema tendrá que exponer métricas y límites de recursos.

Propongo introducir un **Resource Management Framework** que unifique:

- CPU.
- Memoria.
- Handles y capacidades.
- Procesos e hilos.
- Recursos de dispositivos.
- Ancho de banda de almacenamiento.
- Uso de red.
- Recursos gráficos.

Cada proceso tendrá contabilidad de consumo y límites configurables.

También estableceremos mecanismos de backpressure para impedir que una aplicación o servicio pueda saturar indiscriminadamente a otros componentes.

### **Objetivos de rendimiento**

No establecería todavía cifras absolutas de rendimiento: no tenemos una plataforma de referencia ni mediciones.

Primero construiremos una infraestructura de benchmarks para medir:

| Área          | Métrica                     |
| ------------- | --------------------------- |
| Scheduler     | Latencia de planificación   |
| IPC           | Latencia y throughput       |
| Memory        | Coste de asignación y mapeo |
| Storage       | IOPS y throughput           |
| Networking    | Throughput y latencia       |
| Startup       | Tiempo de arranque          |
| Compatibility | Tiempo de carga y ejecución |

Cada optimización deberá tener una medición anterior y posterior.

## **9. Seguridad y tolerancia a fallos**

Nuestra arquitectura debe asumir que cualquier servicio puede fallar.

Por eso necesitamos diseñar desde el principio:

- Aislamiento entre procesos.
- Protección de memoria.
- Capacidades no falsificables.
- Validación de mensajes IPC.
- Control de acceso a dispositivos.
- Integridad del arranque.
- Actualizaciones verificables.
- Supervisión de servicios.
- Reinicio controlado de componentes.
- Registro de eventos de seguridad.

Una consideración adicional: reiniciar un servicio no siempre significa recuperar su estado. Tendremos que diseñar protocolos de recuperación y consistencia para servicios como almacenamiento, procesos y dispositivos.

No prometeremos tolerancia automática a cualquier fallo; la recuperación dependerá de las garantías que proporcione cada subsistema.

# **10. Plan maestro de desarrollo**

Este es el orden que recomiendo seguir. No es una estimación de calendario: es una secuencia de dependencias técnicas.

1. **FASE 0 — Architecture Foundation**

   Primera etapa
   - Documento maestro.
   - Contratos entre subsistemas.
   - Decisiones arquitectónicas.
   - Modelo de amenazas.
   - Estructura del repositorio.
   - Toolchain de Rust.
   - Sistema de compilación reproducible.

   *Resultado:* una arquitectura aprobada y una infraestructura de desarrollo.
2. **FASE 1 — Boot & Kernel Foundation**
   - Arranque UEFI.
   - Entrada al kernel Rust.
   - GDT e IDT.
   - Gestión inicial de memoria.
   - Manejo de excepciones.
   - Inicialización de CPU.
   - Salida de diagnóstico.

   *Resultado:* kernel arrancable y depurable.
3. **FASE 2 — Microkernel Core**
   - Scheduler.
   - Threads.
   - Address Spaces.
   - IPC.
   - Capabilities.
   - Gestión de interrupciones.
   - SMP.

   *Resultado:* ejecución aislada y comunicación entre procesos.
4. **FASE 3 — User Space Foundation**
   - Cargador de procesos ELF nativos.
   - Runtime básico.
   - Service Manager.
   - Device Manager.
   - Bibliotecas del sistema.

   *Resultado:* ejecución de servicios fuera del kernel.
5. **FASE 4 — Hardware & I/O**
   - PCI.
   - VirtIO.
   - Almacenamiento.
   - Filesystem.
   - Red.
   - Drivers aislados.

   *Resultado:* sistema operativo capaz de interactuar con dispositivos.
6. **FASE 5 — Native Platform**
   - Shell.
   - Terminal.
   - Gráficos.
   - Audio.
   - Gestión de usuarios.
   - Seguridad.
   - Instalación y actualización.

   *Resultado:* plataforma nativa utilizable.
7. **FASE 6 — Windows Compatibility**
   - PE Loader.
   - DLL Runtime.
   - NT Compatibility.
   - Win32.
   - Registro.
   - COM/RPC.
   - Gráficos y multimedia.

   *Resultado:* ejecución progresiva de aplicaciones Windows seleccionadas.
8. **FASE 7 — Production Engineering**
   - Hardening.
   - Rendimiento.
   - Pruebas de estrés.
   - Recuperación ante fallos.
   - Actualizaciones seguras.
   - Compatibilidad de aplicaciones.
   - Documentación y distribución.

   *Resultado:* preparación para un sistema operativo de uso general.

Hay una decisión estratégica aquí: no esperaremos hasta la fase 6 para pensar en compatibilidad Windows. Desde las primeras fases tendremos en cuenta aspectos como el modelo de procesos, la memoria virtual, las excepciones, los handles y la sincronización que condicionan esa compatibilidad.

# **11. Decisiones arquitectónicas que todavía debemos cerrar**

Tenemos una dirección bastante clara, pero no quiero dar por resueltos aspectos que necesitan un análisis más profundo.

Estos son los puntos que considero críticos antes de escribir el primer componente:

| ID      | Decisión pendiente                                   | Importancia |
| ------- | ---------------------------------------------------- | ----------- |
| ADR-001 | Protocolo de arranque: Limine o cargador UEFI propio | Alta        |
| ADR-002 | Modelo de memoria y espacios de direcciones          | Crítica     |
| ADR-003 | Modelo IPC y transferencia de capacidades            | Crítica     |
| ADR-004 | Diseño del scheduler                                 | Alta        |
| ADR-005 | ABI y formato de aplicaciones nativas                | Alta        |
| ADR-006 | Modelo de drivers y aislamiento                      | Crítica     |
| ADR-007 | Contratos de compatibilidad Windows                  | Crítica     |
| ADR-008 | Estrategia de actualizaciones y recuperación         | Alta        |

Mi recomendación es no cerrar estas decisiones por intuición. Cada una tendrá un documento técnico que compare alternativas, costes, riesgos y consecuencias.

# **12. Cómo quiero que trabajemos a partir de ahora**

Propongo utilizar tres estados para todo el proyecto:

APPROVED

Decisión validada y documentada.

PROPOSED

Propuesta pendiente de revisión.

DEPRECATED

Decisión reemplazada por otra.

Y una regla adicional: cada subsistema deberá tener un documento propio con esta estructura:

```
SUBSYSTEM SPECIFICATION

1. Purpose
2. Scope
3. Responsibilities
4. Non-responsibilities
5. Architecture
6. Public Interfaces
7. Dependencies
8. Data Structures
9. Security Model
10. Failure Handling
11. Performance Requirements
12. Testing Strategy
13. Acceptance Criteria
```

Esto nos permitirá trabajar con precisión y evitar que la arquitectura se degrade con el paso del tiempo.

# **Mi propuesta para nuestro siguiente paso**

Siguiente hito recomendado

# **FASE 0 — Architecture Foundation**

**Construir la especificación técnica fundacional.**

No comenzaría todavía por el scheduler ni por el gestor de memoria. Primero debemos cerrar las interfaces fundamentales sobre las que se apoyará todo lo demás.

Orden de trabajo:

1. Definir la arquitectura definitiva del microkernel.
2. Diseñar el modelo de procesos, hilos y capacidades.
3. Diseñar el protocolo IPC.
4. Definir la arquitectura de memoria.
5. Establecer el modelo de drivers.
6. Definir el modelo de compatibilidad Windows.
7. Formalizar los contratos entre subsistemas.
8. Preparar el repositorio y el entorno de compilación.

   **Primer documento técnico**

   SPEC-001
   ## **Microkernel Architecture Specification**
   La especificación que determinará las fronteras, responsabilidades, mecanismos y contratos del núcleo.

   Comenzar SPEC-001&#x20;

Una última reflexión: nuestro mayor desafío no será conseguir que el kernel arranque. Será conseguir que veinte o treinta subsistemas independientes puedan evolucionar durante años sin perder coherencia, rendimiento ni seguridad.

**Esa es la arquitectura que quiero que construyamos.** Y vamos a tratar cada decisión como si mañana tuviera que mantenerla un equipo completo de ingenieros.
