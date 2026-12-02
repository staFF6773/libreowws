#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

ESP_IMAGE="${ESP_IMAGE:-dist/esp.img}"
QEMU_DISPLAY="${QEMU_DISPLAY:-gtk}"
QEMU_MEMORY="${QEMU_MEMORY:-1024}"
QEMU_BIN="${QEMU_BIN:-qemu-system-x86_64}"

if [[ ! -f "$ESP_IMAGE" ]]; then
    echo "error: no existe $ESP_IMAGE; ejecuta ./scripts/make-esp.sh" >&2
    exit 1
fi
if ! command -v "$QEMU_BIN" >/dev/null 2>&1; then
    echo "error: falta $QEMU_BIN" >&2
    exit 1
fi

OVMF_FD="${OVMF_FD:-}"
if [[ -z "$OVMF_FD" && -n "${OVMF:-}" ]]; then
    if [[ -d "$OVMF" ]]; then
        OVMF_FD="$OVMF/FV/OVMF.fd"
    else
        OVMF_FD="$OVMF"
    fi
fi
if [[ -z "$OVMF_FD" ]]; then
    for candidate in \
        /usr/share/OVMF/OVMF.fd \
        /usr/share/edk2/ovmf/OVMF.fd \
        /usr/share/edk2/x64/OVMF.fd \
        /usr/share/ovmf/OVMF.fd; do
        if [[ -f "$candidate" ]]; then
            OVMF_FD="$candidate"
            break
        fi
    done
fi
if [[ -z "$OVMF_FD" ]] && command -v nix >/dev/null 2>&1; then
    OVMF_STORE="$(nix build --no-link --print-out-paths 'nixpkgs#OVMF.fd' 2>/dev/null || true)"
    if [[ -n "$OVMF_STORE" && -f "$OVMF_STORE/FV/OVMF.fd" ]]; then
        OVMF_FD="$OVMF_STORE/FV/OVMF.fd"
    fi
fi
if [[ -z "$OVMF_FD" || ! -f "$OVMF_FD" ]]; then
    echo "error: no se encontro OVMF.fd; define OVMF_FD=/ruta/OVMF.fd" >&2
    exit 1
fi

echo "OVMF: $OVMF_FD"
echo "ESP:  $ESP_IMAGE"
echo "Para salir de QEMU usa Ctrl-A X si usas QEMU_DISPLAY=none."

exec "$QEMU_BIN" \
    -machine q35 \
    -m "$QEMU_MEMORY" \
    -bios "$OVMF_FD" \
    -drive "file=$ESP_IMAGE,format=raw" \
    -display "$QEMU_DISPLAY" \
    -serial mon:stdio
