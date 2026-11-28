# P001 — Evaluación del mecanismo de arranque

**Estado:** Propuesta para este prototipo  
**Ámbito:** Exclusivamente P001 — Arranque mínimo del kernel  
**No constituye:** una decisión arquitectónica definitiva de OpenWindow

## 1. Pregunta

¿Qué mecanismo conviene utilizar para cargar el kernel experimental en una máquina virtual x86-64 con firmware UEFI?

Se comparan dos alternativas:

- Un cargador UEFI propio, escrito como aplicación UEFI.
- Limine, un cargador existente que implementa el protocolo de arranque Limine.

## 2. Alternativa A: cargador UEFI propio

Una aplicación UEFI puede utilizar los servicios de arranque del firmware para localizar y cargar el kernel, reservar memoria, obtener el mapa de memoria y preparar la transferencia de control.

La transición es delicada: antes de llamar a ExitBootServices(), el cargador debe obtener el mapa de memoria vigente y utilizar su MapKey. Si el mapa cambia y la clave deja de ser válida, la llamada puede fallar y el cargador debe obtener el mapa actualizado e intentarlo de nuevo. Después de una llamada exitosa, los servicios de arranque dejan de estar disponibles y el sistema operativo asume la responsabilidad de administrar los recursos de la plataforma.

**Ventajas**
- Control directo sobre el flujo de carga.
- Aprendizaje profundo de las interfaces UEFI y de la transición de propiedad de memoria.
- Menos dependencia de un protocolo de terceros en una etapa futura.

**Costes y riesgos**
- Aumenta el alcance del experimento.
- Obliga a resolver lectura de archivos, carga del ejecutable, asignación de memoria y transferencia de control.
- Introduce complejidad de firmware antes de validar la entrada al kernel.
- Hace más difícil aislar errores del cargador frente a errores del kernel.

## 3. Alternativa B: Limine

Limine es un cargador que implementa el protocolo de arranque Limine. El protocolo define una interfaz de solicitudes y respuestas entre el kernel y el cargador. Entre las prestaciones documentadas se encuentra la entrega de información de memoria y otros datos de plataforma.

El protocolo soporta x86-64 y define la convención de llamada esperada para esa arquitectura. El kernel debe respetar las estructuras, revisiones y condiciones documentadas; no debe asumir direcciones virtuales fijas ni interpretar como permanentes datos que el protocolo marque como recuperables por el cargador.

**Ventajas**
- Reduce el trabajo ajeno al objetivo principal de P001.
- Permite concentrar el experimento en la entrada al kernel, la salida serie y la validación de respuestas del protocolo.
- Proporciona una interfaz documentada para recibir información del entorno de arranque.
- Permite posponer la implementación de un cargador propio sin impedir investigarla más adelante.

**Costes y riesgos**
- Añade una dependencia externa durante el arranque.
- El kernel debe implementar correctamente el protocolo y respetar sus revisiones.
- El comportamiento observado depende de la versión del cargador utilizada; por eso se deberán registrar y fijar las versiones.
- No demuestra que OpenWindow tenga un cargador propio.

## 4. Comparación

| Criterio | Cargador UEFI propio | Limine |
|---|---|---|
| Control del proceso de carga | Alto | Delegado al cargador |
| Complejidad inicial | Alta | Menor |
| Aprendizaje específico de UEFI | Alto | Parcial |
| Enfoque en el kernel | Menos directo | Directo |
| Dependencia externa | Menor | Sí |
| Adecuación al objetivo acotado de P001 | Menor | Mayor |

## 5. Recomendación para P001

Se propone utilizar Limine en este prototipo.

La razón es de alcance: P001 busca demostrar que podemos construir un kernel mínimo en Rust, recibir el control y emitir diagnóstico por puerto serie. No busca desarrollar todavía un cargador de sistema operativo.

Limine permite estudiar el contrato entre cargador y kernel sin convertir el cargador en el proyecto principal del experimento.

## 6. Límites de esta recomendación

Esta recomendación:

- Solo aplica a P001.
- No selecciona el cargador definitivo de OpenWindow.
- No descarta un cargador UEFI propio en otro prototipo.
- No implica que el kernel de OpenWindow deba depender permanentemente de Limine.

Si más adelante investigamos un cargador propio, ese trabajo tendrá su propio objetivo, hipótesis, pruebas y evidencias.

## 7. Trabajo técnico que deberá verificarse durante P001

- Identificar y fijar una versión concreta de Limine y de su protocolo.
- Preparar una imagen arrancable UEFI para QEMU/OVMF.
- Declarar las solicitudes del protocolo necesarias para el experimento.
- Verificar la entrada efectiva al kernel.
- Obtener y validar la respuesta de mapa de memoria, sin asumir que toda región es utilizable.
- Inicializar una salida serie independiente de la consola gráfica.
- Registrar las versiones y los comandos exactos de compilación y ejecución.

## 8. Fuentes técnicas

- [Especificación oficial del protocolo Limine](https://github.com/Limine-Bootloader/limine-protocol/blob/trunk/PROTOCOL.md)
- [Repositorio oficial de Limine](https://github.com/limine-bootloader/limine)
- [Especificación UEFI 2.10 — Boot Services](https://uefi.org/specs/UEFI/2.10/07_Services_Boot_Services.html)
- [UEFI — ExitBootServices()](https://uefi.org/specs/UEFI/2.10/07_Services_Boot_Services.html#efi-boot-services-exitbootservices)

## 9. Resultado de la evaluación

**Recomendación:** Limine para P001, pendiente de validación práctica durante la implementación.

La decisión definitiva del mecanismo de arranque de OpenWindow permanece abierta y deberá tratarse en su correspondiente documento de decisión arquitectónica.
