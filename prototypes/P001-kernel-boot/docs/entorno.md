# Entorno de desarrollo de P001

## Plataforma

- Arquitectura: x86-64.
- Firmware virtual: UEFI mediante OVMF.
- Cargador: Limine.
- Lenguaje: Rust sin biblioteca estándar.
- Objetivo de compilación: `x86_64-unknown-none`.
- Emulador: QEMU.
- Diagnóstico: puerto serie COM1.

## Herramientas

- Rust nightly indicado en `rust-toolchain.toml`.
- Cargo y rust-lld.
- QEMU para x86-64.
- Firmware OVMF.
- Ejecutable UEFI x86-64 de Limine (`BOOTX64.EFI`).

La automatización de GitHub Actions instala QEMU y OVMF desde Ubuntu e incorpora Limine v12.9.6 desde su paquete binario. El workflow verifica el SHA-256 del archivo descargado antes de utilizarlo. La versión está fijada para que la prueba sea reproducible.

## Compilación

Desde esta carpeta:

```sh
cargo build --release
```

## Preparación de la unidad EFI virtual

Indicar la ruta al ejecutable UEFI de Limine:

```sh
make preparar-esp LIMINE_EFI=/ruta/a/BOOTX64.EFI
```

El Makefile copia el ejecutable a `EFI/BOOT/BOOTX64.EFI`, coloca la configuración junto al ejecutable y copia el kernel a `boot/kernel.elf`.

## Ejecución

Indicar la ruta al firmware OVMF:

```sh
make ejecutar LIMINE_EFI=/ruta/a/BOOTX64.EFI OVMF_CODE=/ruta/a/OVMF_CODE.fd
```

QEMU conecta el puerto serie a la terminal. La salida serie es la evidencia principal de la entrada al kernel, la validación de la revisión base de Limine y la recepción del mapa de memoria.

## Automatización

El workflow `.github/workflows/p001-kernel.yml` conserva la matriz de formato y compilación para Ubuntu, macOS y Windows. Después, en Ubuntu, instala las herramientas de virtualización, obtiene Limine y ejecuta QEMU con un límite de tiempo. La prueba comprueba mensajes concretos en la salida serie.

## Estado

La compilación multiplataforma está validada. La prueba automatizada de arranque está incorporada al workflow y queda pendiente de ejecución satisfactoria. No se considerará validado el arranque hasta comprobar los mensajes serie esperados.
