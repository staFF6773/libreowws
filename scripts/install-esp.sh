#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

ESP_MOUNT="${ESP_MOUNT:-/boot}"
APP="${APP:-dist/libreowws.efi}"
CONFIG="${CONFIG:-config/libreowws-hardware.cfg}"
ENTRY_LABEL="${ENTRY_LABEL:-libreowws}"
BOOT_NEXT="${BOOT_NEXT:-0}"
SET_DEFAULT="${SET_DEFAULT:-0}"

if [[ "$EUID" -ne 0 ]]; then
    echo "error: ejecuta este script como root" >&2
    echo "ejemplo: nix shell nixpkgs#efibootmgr -c sudo -E ./scripts/install-esp.sh" >&2
    exit 1
fi
if [[ ! -d /sys/firmware/efi ]]; then
    echo "error: el sistema no arranco en modo UEFI" >&2
    exit 1
fi
if [[ ! -f "$APP" ]]; then
    echo "error: no existe $APP; ejecuta ./scripts/build.sh" >&2
    exit 1
fi
if [[ ! -f "$CONFIG" ]]; then
    echo "error: no existe $CONFIG" >&2
    exit 1
fi
if [[ ! -d "$ESP_MOUNT" ]]; then
    echo "error: no existe el punto de montaje $ESP_MOUNT" >&2
    exit 1
fi

SOURCE="$(findmnt -no SOURCE "$ESP_MOUNT")"
FSTYPE="$(findmnt -no FSTYPE "$ESP_MOUNT")"
if [[ "$FSTYPE" != "vfat" ]]; then
    echo "error: $ESP_MOUNT no es FAT32 (tipo detectado: $FSTYPE)" >&2
    exit 1
fi

DISK="$(lsblk -no PKNAME "$SOURCE" | head -n1)"
PARTNUM="$(lsblk -no PARTN "$SOURCE" | head -n1)"
if [[ -z "$DISK" || -z "$PARTNUM" ]]; then
    echo "error: no se pudo deducir disco/particion de $SOURCE" >&2
    exit 1
fi

EFIBOOTMGR="${EFIBOOTMGR:-}"
if [[ -z "$EFIBOOTMGR" ]]; then
    EFIBOOTMGR="$(command -v efibootmgr || true)"
fi
if [[ -z "$EFIBOOTMGR" ]] && command -v nix >/dev/null 2>&1; then
    EFIBOOTMGR="$(nix build --no-link --print-out-paths 'nixpkgs#efibootmgr^out')/bin/efibootmgr"
fi
if [[ -z "$EFIBOOTMGR" || ! -x "$EFIBOOTMGR" ]]; then
    echo "error: falta efibootmgr" >&2
    exit 1
fi

TARGET_DIR="$ESP_MOUNT/EFI/libreowws"
STAMP="$(date +%Y%m%d-%H%M%S)"
if [[ -d "$TARGET_DIR" ]]; then
    cp -a "$TARGET_DIR" "$TARGET_DIR.bak-$STAMP"
    echo "backup: $TARGET_DIR.bak-$STAMP"
fi

install -d -m 0755 "$TARGET_DIR"
install -m 0755 "$APP" "$TARGET_DIR/libreowws.efi"
install -m 0644 "$CONFIG" "$TARGET_DIR/libreowws.cfg"
sync
echo "instalado: $TARGET_DIR/libreowws.efi"
echo "config:    $TARGET_DIR/libreowws.cfg"

BOOTNUM=""
EXISTING="$("$EFIBOOTMGR" -v 2>/dev/null | grep -F '\EFI\libreowws\libreowws.efi' | head -n1 || true)"
if [[ "$EXISTING" =~ ^Boot([0-9A-Fa-f]{4}) ]]; then
    BOOTNUM="${BASH_REMATCH[1]}"
    echo "entrada UEFI existente: Boot$BOOTNUM"
else
    CREATE_OUT="$("$EFIBOOTMGR" -c -d "/dev/$DISK" -p "$PARTNUM" \
        -L "$ENTRY_LABEL" -l '\EFI\libreowws\libreowws.efi')"
    printf '%s\n' "$CREATE_OUT"
    BOOTNUM="$(printf '%s\n' "$CREATE_OUT" | sed -n 's/^Boot\([0-9A-Fa-f]\{4\}\)\*.*/\1/p' | head -n1)"
fi

if [[ -z "$BOOTNUM" ]]; then
    echo "error: no se pudo crear o localizar la entrada UEFI" >&2
    exit 1
fi

if [[ "$BOOT_NEXT" == "1" ]]; then
    "$EFIBOOTMGR" -n "$BOOTNUM"
    echo "BootNext: Boot$BOOTNUM"
fi

if [[ "$SET_DEFAULT" == "1" ]]; then
    ORDER="$("$EFIBOOTMGR" | sed -n 's/^BootOrder: //p')"
    NEW_ORDER="$BOOTNUM"
    for item in ${ORDER//,/ }; do
        if [[ "$item" != "$BOOTNUM" ]]; then
            NEW_ORDER="$NEW_ORDER,$item"
        fi
    done
    "$EFIBOOTMGR" -o "$NEW_ORDER"
    echo "BootOrder actualizado"
fi

echo
echo "BootOrder no se modifico. Para probar:"
echo "  1. reinicia y elige '$ENTRY_LABEL' en el menu de arranque del firmware;"
echo "  2. o ejecuta: sudo efibootmgr -n $BOOTNUM"
echo "La entrada por defecto seguira siendo la actual."
