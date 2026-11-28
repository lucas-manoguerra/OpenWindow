# Decisión de arranque para P001

La evaluación comparativa está documentada en [Evaluación del mecanismo de arranque](decision-arranque.md).

**Recomendación para este prototipo:** utilizar Limine para reducir el alcance del experimento y concentrar el trabajo en la entrada al kernel Rust y la salida serie.

Esta recomendación es específica de P001. No cierra la decisión de arranque del sistema operativo OpenWindow ni descarta desarrollar un cargador UEFI propio en un experimento separado.

La recomendación deberá validarse con una imagen UEFI ejecutada en QEMU/OVMF y pruebas reproducibles.
