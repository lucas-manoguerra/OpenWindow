.PHONY: build preparar-esp ejecutar limpiar

KERNEL := target/x86_64-unknown-none/release/p001-kernel-boot
ESP := $(CURDIR)/build/esp

build:
	cargo build --release

preparar-esp: build
	test -n "$(LIMINE_EFI)" || (echo "Definí LIMINE_EFI con la ruta a BOOTX64.EFI"; exit 1)
	mkdir -p "$(ESP)/EFI/BOOT" "$(ESP)/boot"
	cp "$(LIMINE_EFI)" "$(ESP)/EFI/BOOT/BOOTX64.EFI"
	cp limine.conf "$(ESP)/EFI/BOOT/limine.conf"
	cp "$(KERNEL)" "$(ESP)/boot/kernel.elf"

ejecutar: preparar-esp
	test -n "$(OVMF_CODE)" || (echo "Definí OVMF_CODE con la ruta al firmware OVMF_CODE.fd"; exit 1)
	qemu-system-x86_64 \
		-machine q35 \
		-m 256M \
		-display none \
		-serial stdio \
		-no-reboot \
		-no-shutdown \
		-drive if=pflash,format=raw,unit=0,file="$(OVMF_CODE)",readonly=on \
		-drive format=raw,file=fat:rw:"$(ESP)"

limpiar:
	cargo clean
	rm -rf build
