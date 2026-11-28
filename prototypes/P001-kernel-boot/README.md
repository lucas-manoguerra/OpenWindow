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

## 5. Entorno de prueba previsto

- Arquitectura: x86-64.
- Firmware: UEFI.
- Máquina virtual: QEMU con firmware OVMF.
- Lenguaje: Rust, en modalidad `no_std` cuando corresponda.
- Salida de diagnóstico: puerto serie virtual.

El proyecto inicial fija Rust nightly-2026-10-30, el target `x86_64-unknown-none` y la dependencia `limine` 0.6.5. Los requisitos y comandos están en [Entorno de desarrollo](docs/entorno.md).

## 6. Implementación inicial

Existe un esqueleto Cargo con punto de entrada, salida serie COM1 y solicitudes del protocolo Limine para validar la revisión base y recibir el mapa de memoria. También se incorporaron un script de enlace, configuración del cargador y tareas Make para preparar una unidad EFI virtual y ejecutar QEMU.

La compilación de lanzamiento y la comprobación de formato ya pasaron en los runners de Ubuntu, macOS y Windows de GitHub Actions. El resultado está registrado en [la ejecución 3 de P001](https://github.com/lucas-manoguerra/OpenWindow/actions/runs/46178605029), sobre el commit `49b6126d04e96f324fad69fe2627458268f0d2fe`.

Este resultado demuestra que el código compila para el target configurado en esos entornos. No demuestra todavía que la imagen de arranque pueda generarse ni que el kernel arranque en QEMU.

## 7. Pruebas y criterios de aceptación

- [x] El proyecto compile para el objetivo seleccionado en CI (Ubuntu, macOS y Windows).
- [ ] La imagen de arranque pueda generarse de forma reproducible.
- [ ] QEMU inicie la imagen con firmware UEFI.
- [ ] El cargador transfiera el control al código del kernel.
- [ ] El kernel emita un mensaje identificable por el puerto serie.
- [ ] El kernel permanezca ejecutándose sin reinicios ni fallos inesperados.
- [ ] Se documenten los comandos necesarios para reproducir la prueba.

Cada criterio deberá estar respaldado por una prueba o evidencia concreta. La compilación por sí sola no demuestra que el kernel haya arrancado.

## 8. Evidencias

Se conservarán aquí, cuando estén disponibles:

- Comandos de compilación y ejecución.
- Salida serie de QEMU.
- Capturas relevantes.
- Versiones de herramientas.
- Resultados de pruebas y errores encontrados.

El detalle de la primera validación de CI está en [Pruebas](tests/README.md).

## 9. Conclusiones

Se completará al cerrar el experimento. Debe distinguir claramente:

- Qué se demostró.
- Qué no se pudo demostrar.
- Qué problemas aparecieron.
- Qué conocimientos pueden ser útiles para OpenWindow.
- Qué alternativas conviene investigar en otros prototipos.

## 10. Relación con el proyecto principal

Este prototipo no modifica ni reemplaza la arquitectura documentada en la raíz del repositorio. Cualquier propuesta de incorporar resultados al proyecto principal deberá evaluarse y documentarse por separado.
