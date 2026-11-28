# Pruebas de P001

## Validación de compilación en GitHub Actions

**Resultado:** Correcto  
**Ejecución:** [P001 - compilación multiplataforma, ejecución 3](https://github.com/lucas-manoguerra/OpenWindow/actions/runs/46178605029)  
**Commit probado:** `49b6126d04e96f324fad69fe2627458268f0d2fe)

| Sistema | Verificación de formato | Compilación release |
|---|---|---|
| Ubuntu | Correcta | Correcta |
| macOS | Correcta | Correcta |
| Windows | Correcta | Correcta |

La compilación utilizó Rust nightly-2026-10-30 y el target `x86_64-unknown-none`. Cargo compiló la dependencia `limine` 0.6.5 y el paquete `p001-kernel-boot`.

## Prueba automatizada de arranque UEFI

Se incorporó al workflow una etapa exclusiva de Ubuntu que:

1. Instala QEMU y OVMF desde los paquetes de Ubuntu.
2. Descarga el paquete binario de Limine v12.9.6 y verifica su SHA-256.
3. Prepara la unidad EFI virtual con el Makefile del prototipo.
4. Ejecuta QEMU durante un intervalo acotado y captura la salida serie.
5. Busca los mensajes de entrada al kernel, revisión base compatible, mapa de memoria recibido y kernel en ejecución.

**Estado:** Pendiente de resultado de GitHub Actions. La configuración de la prueba no es evidencia de que el arranque ya haya funcionado.

## Alcance de la evidencia de compilación

La ejecución multiplataforma confirma el formato y la compilación del binario para el target configurado. No confirma por sí misma:

- La generación de la imagen EFI.
- La carga del kernel por Limine.
- La transferencia real de control al punto de entrada.
- La salida serie durante la ejecución.
- La recepción del mapa de memoria.
- La estabilidad del kernel en QEMU.

## Historial

- Primera ejecución: falló en la comprobación de formato por el orden de importaciones.
- Corrección: se ordenaron las importaciones en `src/main.rs`.
- Segunda ejecución: formato y compilación correctos en Ubuntu, macOS y Windows.
- Se añadió una etapa de arranque UEFI en QEMU para Ubuntu; se registrará aquí su resultado una vez que termine.
