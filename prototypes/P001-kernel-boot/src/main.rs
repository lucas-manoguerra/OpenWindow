#![no_std]
#![no_main]

use core::arch::asm;
use core::panic::PanicInfo;
use limine::request::MemmapRequest;
use limine::{BaseRevision, RequestsEndMarker, RequestsStartMarker};

const PUERTO_COM1: u16 = 0x3F8;

#[used]
#[unsafe(link_section = ".limine_req_start")]
static MARCADOR_INICIO: RequestsStartMarker = RequestsStartMarker::new();

#[used]
#[unsafe(link_section = ".limine_reqs")]
static REVISION_BASE: BaseRevision = BaseRevision::new();

#[used]
#[unsafe(link_section = ".limine_reqs")]
static SOLICITUD_MAPA_MEMORIA: MemmapRequest = MemmapRequest::new();

#[used]
#[unsafe(link_section = ".limine_req_end")]
static MARCADOR_FIN: RequestsEndMarker = RequestsEndMarker::new();

unsafe fn escribir_puerto(puerto: u16, valor: u8) {
    unsafe {
        asm!(
            "out dx, al",
            in("dx") puerto,
            in("al") valor,
            options(nomem, nostack, preserves_flags)
        );
    }
}

unsafe fn leer_puerto(puerto: u16) -> u8 {
    let valor: u8;

    unsafe {
        asm!(
            "in al, dx",
            in("dx") puerto,
            out("al") valor,
            options(nomem, nostack, preserves_flags)
        );
    }

    valor
}

fn inicializar_serie() {
    unsafe {
        escribir_puerto(PUERTO_COM1 + 1, 0x00);
        escribir_puerto(PUERTO_COM1 + 3, 0x80);
        escribir_puerto(PUERTO_COM1, 0x01);
        escribir_puerto(PUERTO_COM1 + 1, 0x00);
        escribir_puerto(PUERTO_COM1 + 3, 0x03);
        escribir_puerto(PUERTO_COM1 + 2, 0xC7);
        escribir_puerto(PUERTO_COM1 + 4, 0x0B);
    }
}

fn escribir_byte(valor: u8) {
    unsafe {
        while leer_puerto(PUERTO_COM1 + 5) & 0x20 == 0 {
            asm!("pause", options(nomem, nostack, preserves_flags));
        }

        escribir_puerto(PUERTO_COM1, valor);
    }
}

fn escribir_texto(texto: &str) {
    for byte in texto.bytes() {
        if byte == b'\n' {
            escribir_byte(b'\r');
        }

        escribir_byte(byte);
    }
}

fn escribir_numero(mut numero: usize) {
    let mut digitos = [0u8; 20];
    let mut cantidad = 0;

    if numero == 0 {
        escribir_byte(b'0');
        return;
    }

    while numero > 0 {
        digitos[cantidad] = b'0' + (numero % 10) as u8;
        cantidad += 1;
        numero /= 10;
    }

    while cantidad > 0 {
        cantidad -= 1;
        escribir_byte(digitos[cantidad]);
    }
}

fn detener() -> ! {
    loop {
        unsafe {
            asm!("cli", "hlt", options(nomem, nostack));
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    inicializar_serie();
    escribir_texto("\nOpenWindow Labs - P001 Kernel Boot\n");
    escribir_texto("-----------------------------------\n");
    escribir_texto("[OK] Entrada al kernel Rust\n");

    if !REVISION_BASE.is_supported() {
        escribir_texto("[ERROR] Revision del protocolo Limine no compatible\n");
        detener();
    }

    escribir_texto("[OK] Revision base del protocolo Limine\n");

    match SOLICITUD_MAPA_MEMORIA.response() {
        Some(respuesta) => {
            let entradas = respuesta.entries();
            escribir_texto("[OK] Mapa de memoria recibido. Entradas: ");
            escribir_numero(entradas.len());
            escribir_texto("\n");
        }
        None => {
            escribir_texto("[ERROR] No se recibio el mapa de memoria\n");
            detener();
        }
    }

    escribir_texto("P001: kernel en ejecucion.\n");

    detener()
}

#[panic_handler]
fn gestionar_panico(_informacion: &PanicInfo) -> ! {
    escribir_texto("[PANICO] El kernel detuvo su ejecucion.\n");
    detener()
}
