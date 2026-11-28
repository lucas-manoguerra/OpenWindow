# Entorno de desarrollo de P001

## Plataforma prevista

- Arquitectura: x86-64.
- Firmware virtual: UEFI mediante OVMF.
- Cargador: Limine.
- Lenguaje: Rust sin biblioteca estándar.
- Objetivo de compilación: `x86_64-unknown-none`.
- Emulador: QEMU.
- Diagnóstico: puerto serie COM1.

## Herramientas necesarias

- Rust nightly indicado en `rust-toolchain.toml`.
- Cargo y rust-lld.
- QEMU para x86-64.
- Firmware OVMF.
- Ejecutable UEFI x86-64 de Limine (`BOOTX64.EFI`).

## Compilación

Desde esta carpeta:

```sh
cargo build --release
```

## Preparación de la unidad EFI virtual

Indicar la ruta local al ejecutable UEFI de Limine y preparar el directorio FAT virtual:

```sh
make preparar-esp LIMINE_EFI=/ruta/a/BOOTX64.EFI
```

## Ejecución

Indicar la ruta al firmware OVMF:

```sh
make ejecutar LIMINE_EFI=/ruta/a/BOOTX64.EFI OVMF_CODE=/ruta/a/OVMF_CODE.fd
```

QEMU conectará el puerto serie a la terminal. La salida serie será la evidencia principal de la entrada al kernel y de la recepción del mapa de memoria.

## Estado de validación

Estos comandos describen el procedimiento previsto. Todavía no se han ejecutado en un entorno de pruebas y, por lo tanto, no constituyen una validación del prototipo.
