# P001 — Arranque mínimo del kernel

**Estado:** En desarrollo  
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
- Validar la revisión base del protocolo Limine y obtener el mapa de memoria.
- Permanecer en un estado de espera controlado.

Para este prototipo se recomienda Limine. La comparación y sus límites están documentados en [Evaluación del mecanismo de arranque](docs/decision-arranque.md). Esta elección experimental no cierra la decisión arquitectónica del proyecto principal.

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

## 5. Entorno de prueba

- Arquitectura: x86-64.
- Firmware: UEFI mediante OVMF.
- Máquina virtual: QEMU.
- Cargador: Limine.
- Lenguaje: Rust, en modalidad `no_std`.
- Salida de diagnóstico: puerto serie COM1.

El proyecto fija Rust nightly-2026-10-30, el target `x86_64-unknown-none` y la dependencia Rust `limine` 0.6.5. La prueba de arranque usa el binario UEFI de Limine v12.9.6, fijado explícitamente en el workflow. Son componentes distintos: la crate proporciona las estructuras del protocolo al kernel y el binario EFI implementa el cargador.

Los requisitos y comandos están en [Entorno de desarrollo](docs/entorno.md).

## 6. Implementación y CI

El esqueleto Cargo incluye punto de entrada, salida serie COM1 y solicitudes del protocolo Limine para validar la revisión base y recibir el mapa de memoria. También incluye un script de enlace, configuración del cargador y tareas Make para preparar una unidad EFI virtual y ejecutar QEMU.

La compilación y la comprobación de formato pasaron en Ubuntu, macOS y Windows en [la ejecución 3 de P001](https://github.com/lucas-manoguerra/OpenWindow/actions/runs/46178605029), sobre el commit `49b6126d04e96f324fad69fe2627458268f0d2fe`.

Se agregó al workflow una etapa posterior para instalar QEMU y OVMF en Ubuntu, obtener una versión fijada de Limine, preparar la unidad EFI virtual y arrancar el kernel. La etapa busca mensajes concretos en la salida serie. La incorporación del workflow no equivale a una prueba superada: su resultado debe revisarse en GitHub Actions.

## 7. Pruebas y criterios de aceptación

- [x] El proyecto compila para el objetivo seleccionado en CI (Ubuntu, macOS y Windows).
- [ ] La imagen de arranque puede generarse de forma reproducible.
- [ ] QEMU inicia la imagen con firmware UEFI.
- [ ] El cargador transfiere el control al código del kernel.
- [ ] El kernel emite un mensaje identificable por el puerto serie.
- [ ] La revisión base del protocolo Limine se valida correctamente.
- [ ] El kernel recibe el mapa de memoria.
- [ ] El kernel permanece ejecutándose sin reinicios ni fallos inesperados.
- [ ] Se documentan los comandos necesarios para reproducir la prueba.

Cada criterio deberá estar respaldado por una prueba o evidencia concreta. La compilación por sí sola no demuestra que el kernel haya arrancado.

## 8. Evidencias

Se conservarán aquí:

- Comandos de compilación y ejecución.
- Salida serie de QEMU.
- Capturas relevantes.
- Versiones de herramientas.
- Resultados de pruebas y errores encontrados.

El detalle de la validación de compilación y de las próximas pruebas está en [Pruebas](tests/README.md).

## 9. Conclusiones

Se completará al cerrar el experimento. Debe distinguir claramente qué se demostró, qué no se pudo demostrar, qué problemas aparecieron y qué conocimientos pueden ser útiles para OpenWindow.

## 10. Relación con el proyecto principal

Este prototipo no modifica ni reemplaza la arquitectura documentada en la raíz del repositorio. Cualquier propuesta de incorporar resultados al proyecto principal deberá evaluarse y documentarse por separado.
