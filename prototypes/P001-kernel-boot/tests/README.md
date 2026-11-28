# Pruebas de P001

## Validación de compilación en GitHub Actions

**Resultado:** Correcto  
**Ejecución:** [P001 - compilación multiplataforma, ejecución 3](https://github.com/lucas-manoguerra/OpenWindow/actions/runs/46178605029)  
**Commit probado:** `49b6126d04e96f324fad69fe2627458268f0d2fe)

La matriz de CI completó correctamente los siguientes pasos en los tres runners:

| Sistema | Verificación de formato | Compilación release |
|---|---|---|
| Ubuntu | Correcta | Correcta |
| macOS | Correcta | Correcta |
| Windows | Correcta | Correcta |

La compilación utilizó Rust nightly-2026-10-30 y el target `x86_64-unknown-none`. Cargo compiló la dependencia `limine` 0.6.5 y el paquete `p001-kernel-boot`.

## Alcance de esta evidencia

Esta ejecución confirma el formato y la compilación del binario para el target configurado. No confirma:

- La generación de la imagen EFI.
- La carga del kernel por Limine.
- La transferencia real de control al punto de entrada.
- La salida serie durante la ejecución.
- La estabilidad del kernel en QEMU.

## Próxima prueba

Preparar y ejecutar el arranque en QEMU con firmware UEFI en Ubuntu. Registrar el comando exacto, la versión de QEMU/OVMF y la salida serie obtenida.

No se marcará ningún criterio de arranque como cumplido hasta conservar esa evidencia.

## Historial

- Primera ejecución: falló en la comprobación de formato por el orden de importaciones.
- Corrección: se ordenaron las importaciones en `src/main.rs`.
- Segunda ejecución: formato y compilación correctos en Ubuntu, macOS y Windows.
