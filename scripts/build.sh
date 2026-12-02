#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

TARGET="x86_64-unknown-uefi"
TOOLCHAIN="${RUSTUP_TOOLCHAIN:-1.98.1}"
BUILD_PAYLOAD="${BUILD_PAYLOAD:-0}"

if command -v rustup >/dev/null 2>&1; then
    if ! rustup run "$TOOLCHAIN" rustc --version >/dev/null 2>&1; then
        rustup toolchain install "$TOOLCHAIN" --profile minimal --target "$TARGET"
    fi

    TARGET_LIBDIR="$(rustup run "$TOOLCHAIN" rustc --print target-libdir --target "$TARGET" 2>/dev/null || true)"
    if [[ ! -d "$TARGET_LIBDIR" ]]; then
        rustup target add --toolchain "$TOOLCHAIN" "$TARGET"
    fi

    CARGO=(rustup run "$TOOLCHAIN" cargo)
else
    TARGET_LIBDIR="$(rustc --print target-libdir --target "$TARGET" 2>/dev/null || true)"
    if [[ ! -d "$TARGET_LIBDIR" ]]; then
        echo "error: falta el target $TARGET." >&2
        echo "Instala rustup y ejecuta: rustup target add $TARGET" >&2
        exit 1
    fi
    CARGO=(cargo)
fi

"${CARGO[@]}" build --release --locked --target "$TARGET"

mkdir -p dist
cp "target/$TARGET/release/libreowws.efi" dist/libreowws.efi
printf 'libreowws: %s\n' "$(stat -c '%s' dist/libreowws.efi) bytes"

if [[ "$BUILD_PAYLOAD" == "1" ]]; then
    (
        cd tests/payload
        "${CARGO[@]}" build --release --locked --target "$TARGET"
    )
    cp "tests/payload/target/$TARGET/release/libreowws-test-payload.efi" \
        dist/payload.efi
    printf 'payload: %s\n' "$(stat -c '%s' dist/payload.efi) bytes"
fi
