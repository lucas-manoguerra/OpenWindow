# P001 — Arranque mínimo del kernel

**Estado:** Planificado  
**Tipo:** Prototipo experimental  
**Área:** Arranque y fundamentos del kernel

## 1. Objetivo

Construir un kernel mínimo en Rust que pueda ser cargado en una máquina virtual x86-64 y demostrar, mediante evidencia observable, que recibe el control y ejecuta código propio.

Este experimento busca aprender y validar el flujo básico de arranque. No constituye la implementación del kernel principal de OpenWindow.

## 2. Alcance

El prototipo intentará:

- Generar un binario de kernel con Rust en un entorno sin biblioteca estándar.
- Arrancar en una máquina virtual x86-64 con firmware UEFI.
- Recibir el control desde un cargador de arranque.
- Inicializar una salida de diagnóstico por puerto serie.
- Emitir un mensaje identificable de inicio.
- Permanecer en un estado de espera controlado.

La elección del cargador de arranque se documentará como parte del experimento. Este prototipo no cierra la decisión arquitectónica pendiente del proyecto principal sobre cargador propio o Limine.

## 3. Fuera de alcance

No se implementarán en este prototipo:

- Planificador ni multitarea.
- Procesos o espacio de usuario.
- IPC.
- Gestión completa de memoria física o virtual.
- Controladores generales.
- Sistema de archivos.
- Interfaz gráfica.
- Compatibilidad con aplicaciones Windows.

## 4. Hipótesis

Un binario mínimo escrito en Rust puede ser cargado en el entorno virtual definido, recibir el control y demostrar su ejecución mediante una salida serie verificable.

## 5. Entorno de prueba previsto

- Arquitectura: x86-64.
- Firmware: UEFI.
- Máquina virtual: QEMU con firmware OVMF.
- Lenguaje: Rust, en modalidad `no_std` cuando corresponda.
- Salida de diagnóstico: puerto serie virtual.

Las versiones concretas de herramientas y dependencias se registrarán cuando se prepare el entorno reproducible.

## 6. Pruebas y criterios de aceptación

El prototipo se considerará validado cuando:

- [ ] El proyecto compile para el objetivo seleccionado.
- [ ] La imagen de arranque pueda generarse de forma reproducible.
- [ ] QEMU inicie la imagen con firmware UEFI.
- [ ] El cargador transfiera el control al código del kernel.
- [ ] El kernel emita un mensaje identificable por el puerto serie.
- [ ] El kernel permanezca ejecutándose sin reinicios ni fallos inesperados.
- [ ] Se documenten los comandos necesarios para reproducir la prueba.

Cada criterio deberá estar respaldado por una prueba o evidencia concreta. La compilación por sí sola no demuestra que el kernel haya arrancado.

## 7. Evidencias

Se conservarán aquí, cuando estén disponibles:

- Comandos de compilación y ejecución.
- Salida serie de QEMU.
- Capturas relevantes.
- Versiones de herramientas.
- Resultados de pruebas y errores encontrados.

## 8. Conclusiones

Se completará al cerrar el experimento. Debe distinguir claramente:

- Qué se demostró.
- Qué no se pudo demostrar.
- Qué problemas aparecieron.
- Qué conocimientos pueden ser útiles para OpenWindow.
- Qué alternativas conviene investigar en otros prototipos.

## 9. Relación con el proyecto principal

Este prototipo no modifica ni reemplaza la arquitectura documentada en la raíz del repositorio. Cualquier propuesta de incorporar resultados al proyecto principal deberá evaluarse y documentarse por separado.
