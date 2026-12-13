libreowws
=========

libreowws es un pequeño gestor de arranque para máquinas x86_64 con UEFI.
Al encender el equipo, presenta un menú en la consola del firmware. Si
nadie toca el teclado, arranca la entrada predeterminada al cabo de unos
segundos.

Está escrito en Rust `no_std`. Sigue una idea sencilla, inspirada en
Libreboot: mantener el código pequeño, con pocas dependencias y fácil de
revisar. No usa la red ni recopila datos de telemetría.

Cómo funciona
-------------

libreowws consulta las entradas de arranque del firmware (`BootOrder` y
`Boot####`) y busca cargadores conocidos de Linux y Windows en la partición
del sistema EFI (ESP). También puedes añadir entradas a mano.

Si ya usas GRUB, puedes seguir usándolo. Basta con indicar la ruta de su
ejecutable EFI. Para arrancar Linux directamente, necesitas un kernel con
EFI stub y un initrd, ambos en la ESP.

Compilación
-----------

Desde la raíz del árbol de fuentes, con rustup y GCC instalados, ejecuta

    ./scripts/build.sh

El script prepara Rust 1.98.1 y el destino `x86_64-unknown-uefi` mediante
rustup. El ejecutable queda en `dist/libreowws.efi`.

En NixOS, ejecuta `nix-shell` antes de compilar. El entorno incluye también
las herramientas para la prueba que sigue.

Primera prueba
--------------

Puedes probar el menú sin instalar nada en la partición EFI del equipo.
Necesitas QEMU, OVMF, mtools y dosfstools.

    BUILD_PAYLOAD=1 ./scripts/build.sh
    CONFIG=tests/qemu.cfg ./scripts/make-esp.sh
    ./scripts/run-qemu.sh

Al cabo de tres segundos, libreowws debería ejecutar un pequeño programa
EFI que imprime un mensaje y devuelve el control. La segunda entrada del
menú apunta a un archivo inexistente a propósito. Selecciónala para ver
cómo se comporta el gestor cuando falta un cargador.

Si el script no encuentra el firmware, indica dónde está la imagen.

    OVMF_FD=/ruta/OVMF.fd ./scripts/run-qemu.sh

Para probar la lógica del menú y el lector de configuración en Linux,
ejecuta `cargo test -p libreowws-core`. Véase [Pruebas](docs/TESTING.md).

Configuración
-------------

El archivo habitual es `\EFI\libreowws\libreowws.cfg`. Este ejemplo espera
cinco segundos antes de arrancar GRUB.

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
```

En `default` se escribe el identificador que sigue a `entry.`. Si se omite,
se usa la primera entrada. Las rutas parten de la raíz de la ESP. Ajusta
la de GRUB a la ubicación que use tu distribución.

El [archivo de ejemplo](config/libreowws.cfg) incluye también el arranque
directo de Linux y una entrada de macOS para equipos Intel. Consulta la
[referencia de configuración](docs/CONFIG.md) para conocer las demás opciones.

Instalación
-----------

**libreowws es experimental.** Antes de instalarlo, haz una copia de la
ESP, guarda la salida de `efibootmgr -v` y comprueba que puedes elegir tu
cargador anterior desde el firmware. Ten a mano un medio de recuperación.

Sigue la [guía de instalación](docs/INSTALL.md) para copiar el ejecutable
y registrar la entrada UEFI. Prueba esa entrada desde el menú del firmware
antes de dejarla como predeterminada.

Limitaciones
------------

- Solo admite UEFI x86_64. No funciona con BIOS clásico ni Apple Silicon.
- Lee FAT32. No puede cargar un kernel desde ext4, Btrfs, APFS o HFS+.
- Con Secure Boot activo, el firmware debe confiar en la firma del binario.

Véanse las [limitaciones conocidas](docs/LIMITATIONS.md), la descripción
de la [arquitectura](docs/ARCHITECTURE.md) y la
[filosofía del proyecto](docs/PHILOSOPHY.md).

Licencia
--------

libreowws es software libre. Se distribuye bajo la [GNU GPL](LICENSE),
versión 3 o cualquier versión posterior.
