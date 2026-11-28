.PHONY: build preparar-esp imagen-esp ejecutar limpiar

KERNEL := target/x86_64-unknown-none/release/p001-kernel-boot
ESP := $(CURDIR)/build/esp
ESP_IMG := $(CURDIR)/build/openwindow-esp.img
ESP_OFFSET := 1048576

build:
	cargo build --release

preparar-esp: build
	test -n "$(LIMINE_EFI)" || (echo "Definí LIMINE_EFI con la ruta a BOOTX64.EFI"; exit 1)
	mkdir -p "$(ESP)/EFI/BOOT" "$(ESP)/boot"
	cp "$(LIMINE_EFI)" "$(ESP)/EFI/BOOT/BOOTX64.EFI"
	cp limine.conf "$(ESP)/EFI/BOOT/limine.conf"
	cp "$(KERNEL)" "$(ESP)/boot/kernel.elf"

imagen-esp: preparar-esp
	command -v sgdisk >/dev/null
	command -v mkfs.fat >/dev/null
	command -v mcopy >/dev/null
	mkdir -p "$(dir $(ESP_IMG))"
	rm -f "$(ESP_IMG)"
	truncate -s 64M "$(ESP_IMG)"
	sgdisk --clear --new=1:2048: --typecode=1:EF00 --change-name=1:OPENWINDOW_ESP "$(ESP_IMG)"
	mkfs.fat -F 32 --offset=2048 "$(ESP_IMG)"
	mmd -i "$(ESP_IMG)@@$(ESP_OFFSET)" ::/EFI
	mmd -i "$(ESP_IMG)@@$(ESP_OFFSET)" ::/EFI/BOOT
	mmd -i "$(ESP_IMG)@@$(ESP_OFFSET)" ::/boot
	mcopy -i "$(ESP_IMG)@@$(ESP_OFFSET)" "$(ESP)/EFI/BOOT/BOOTX64.EFI" ::/EFI/BOOT/
	mcopy -i "$(ESP_IMG)@@$(ESP_OFFSET)" "$(ESP)/EFI/BOOT/limine.conf" ::/EFI/BOOT/
	mcopy -i "$(ESP_IMG)@@$(ESP_OFFSET)" "$(ESP)/boot/kernel.elf" ::/boot/

ejecutar: imagen-esp
	test -n "$(OVMF_CODE)" || (echo "Definí OVMF_CODE con la ruta al firmware OVMF_CODE.fd"; exit 1)
	qemu-system-x86_64 \
		-machine q35 \
		-m 256M \
		-display none \
		-serial stdio \
		-no-reboot \
		-no-shutdown \
		-drive if=pflash,format=raw,unit=0,file="$(OVMF_CODE)",readonly=on \
		-drive if=ide,format=raw,file="$(ESP_IMG)" \
		-boot order=c

limpiar:
	cargo clean
	rm -rf build
