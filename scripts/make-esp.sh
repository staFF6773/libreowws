#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

ESP_IMAGE="${ESP_IMAGE:-dist/esp.img}"
ESP_SIZE_MB="${ESP_SIZE_MB:-64}"
CONFIG="${CONFIG:-config/libreowws.cfg}"

if [[ ! -f dist/libreowws.efi ]]; then
    ./scripts/build.sh
fi
if [[ ! -f "$CONFIG" ]]; then
    echo "error: no existe el archivo de configuracion $CONFIG" >&2
    exit 1
fi
for tool in dd mkfs.vfat mmd mcopy; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "error: falta la herramienta $tool (dosfstools/mtools)" >&2
        exit 1
    fi
done

mkdir -p "$(dirname "$ESP_IMAGE")"
rm -f "$ESP_IMAGE"
dd if=/dev/zero of="$ESP_IMAGE" bs=1M count="$ESP_SIZE_MB" status=none
mkfs.vfat -F 32 "$ESP_IMAGE" >/dev/null

mmd -i "$ESP_IMAGE" ::EFI ::EFI/BOOT ::EFI/libreowws
mcopy -i "$ESP_IMAGE" dist/libreowws.efi ::EFI/BOOT/BOOTX64.EFI
mcopy -i "$ESP_IMAGE" dist/libreowws.efi ::EFI/libreowws/libreowws.efi
mcopy -i "$ESP_IMAGE" "$CONFIG" ::EFI/libreowws/libreowws.cfg

if [[ -f dist/payload.efi ]]; then
    mmd -i "$ESP_IMAGE" ::EFI/test
    mcopy -i "$ESP_IMAGE" dist/payload.efi ::EFI/test/payload.efi
fi

echo "ESP creada: $ESP_IMAGE (${ESP_SIZE_MB} MiB)"
mdir -i "$ESP_IMAGE" ::EFI
