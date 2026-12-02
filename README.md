# libreowws

Gestor de arranque UEFI minimalista, escrito en Rust `no_std` y pensado con la
filosofia de libreboot: software libre, pocas dependencias, sin red, sin
telemetria y facil de auditar.

`libreowws` no es un fork de GRUB. Es una aplicacion EFI pequena que descubre
entradas UEFI, lee una configuracion INI y lanza cargadores o kernels.

## Estado

MVP funcional:

- Arranque como aplicacion EFI `x86_64`.
- Menu de texto con navegacion, timeout y entrada por defecto.
- Deteccion de entradas `Boot####`/`BootOrder` de la NVRAM.
- Deteccion de Windows y cargadores Linux conocidos en la ESP.
- Chainload de imagenes EFI con `LoadImage` + `StartImage`.
- Arranque directo de Linux con kernel EFI stub + initrd desde FAT32.
- Deteccion de macOS Intel mediante entradas NVRAM.
- Configuracion INI propia.
- Build reproducible con toolchain fijado.
- Pruebas unitarias de la logica de configuracion, menu y device paths.
- Probado en QEMU/OVMF con un payload EFI de prueba y con un kernel Linux
  7.2.9 + initrd de NixOS.

## Limitaciones principales

- Solo UEFI x86_64. No hay BIOS legacy ni payload de coreboot/libreboot.
- Solo lee FAT32/ESP. No lee kernels en ext4, btrfs, APFS ni HFS+.
- macOS solo en Macs Intel con UEFI. Apple Silicon no usa UEFI y no esta
  soportado.
- Secure Boot bloquea binarios sin firmar.
- No es un gestor grafico; usa la consola de texto del firmware.

Lee [docs/LIMITATIONS.md](docs/LIMITATIONS.md) antes de instalarlo.

## Compilar

Requisitos:

- Rust 1.98.1 o compatible con el target `x86_64-unknown-uefi`.
- `rustup` con el target instalado.
- `gcc` para el enlazador.
- `mtools` y `dosfstools` para crear la imagen ESP.
- QEMU y OVMF para probar.

```sh
rustup target add x86_64-unknown-uefi
./scripts/build.sh
```

El binario queda en `dist/libreowws.efi`.

En NixOS:

```sh
nix-shell
./scripts/build.sh
```

Para construir tambien el payload de prueba:

```sh
BUILD_PAYLOAD=1 ./scripts/build.sh
```

## Probar en QEMU

```sh
./scripts/make-esp.sh
./scripts/run-qemu.sh
```

El script busca `OVMF.fd` automaticamente. Tambien puedes indicarlo:

```sh
OVMF_FD=/ruta/OVMF.fd ./scripts/run-qemu.sh
```

Para una prueba automatica sin ventana:

```sh
QEMU_DISPLAY=none ./scripts/run-qemu.sh
```

## Instalar

1. Compila `libreowws.efi`.
2. Copia el binario y la configuracion a la ESP.
3. Crea una entrada UEFI con `efibootmgr`.

Ejemplo orientativo, sustituye `sdX` y `1` por tu disco y particion EFI:

```sh
sudo mkdir -p /boot/efi/EFI/libreowws
sudo cp dist/libreowws.efi /boot/efi/EFI/libreowws/
sudo cp config/libreowws.cfg /boot/efi/EFI/libreowws/
sudo efibootmgr -c -d /dev/sdX -p 1 -L "libreowws" \
  -l '\EFI\libreowws\libreowws.efi'
```

Comprueba con `efibootmgr -v` y guarda una entrada de recuperacion al firmware
o a tu cargador anterior antes de cambiar el orden de arranque.

Mas detalles en [docs/INSTALL.md](docs/INSTALL.md).

## Configuracion

Archivo por defecto:

```text
\EFI\libreowws\libreowws.cfg
```

Tambien se busca:

```text
\EFI\BOOT\libreowws.cfg
\libreowws.cfg
```

Ejemplo:

```ini
[menu]
title = Mi equipo
timeout = 5
default = linux

[entry.linux]
title = Linux
chainload = \EFI\Linux\grubx64.efi

[entry.windows]
title = Windows
chainload = \EFI\Microsoft\Boot\bootmgfw.efi

[entry.macos]
title = macOS
nvram = macOS
```

Referencia completa en [docs/CONFIG.md](docs/CONFIG.md).

## Filosofia

- GPL-3.0-or-later.
- Sin red, sin telemetria y sin actualizaciones automaticas.
- Sin blobs propietarios anadidos por el proyecto.
- Dependencias minimas.
- Toolchain y `Cargo.lock` fijados.
- Sin confianza implicita en claves Secure Boot de terceros.
- Documentacion y decisiones tecnicas visibles.

Mas en [docs/PHILOSOPHY.md](docs/PHILOSOPHY.md).

## Estructura

```text
core/        logica independiente de UEFI, con tests en host
src/         aplicacion EFI: consola, FAT32, NVRAM, chainload
config/      configuracion de ejemplo
scripts/     build, creacion de ESP y QEMU
tests/       payload EFI de prueba y configuracion QEMU
docs/        arquitectura, instalacion, configuracion y limitaciones
```

## Licencia

GPL-3.0-or-later. Consulta [LICENSE](LICENSE).
