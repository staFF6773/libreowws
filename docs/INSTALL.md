# Instalacion

## Antes de empezar

`libreowws` es un gestor de arranque experimental. Antes de instalarlo:

1. Haz copia de seguridad de la ESP.
2. Anota la salida de `efibootmgr -v`.
3. Comprueba que puedes entrar en la UEFI del firmware para elegir otro
   dispositivo o entrada de arranque.
4. Ten a mano un medio de recuperacion.

No cambies el orden de arranque hasta que libreowws arranque correctamente.

## Requisitos

- Sistema x86_64 con UEFI.
- Particion EFI FAT32.
- Secure Boot desactivado o un binario firmado por tu propia clave.
- Acceso de root para copiar a la ESP y crear la entrada UEFI.

## Compilar

Con rustup:

```sh
rustup target add x86_64-unknown-uefi
./scripts/build.sh
```

Con Nix:

```sh
nix-shell
./scripts/build.sh
```

Resultado:

```text
dist/libreowws.efi
```

## Instalacion asistida

El script copia el binario y `config/libreowws-hardware.cfg` a la ESP, hace una
copia de seguridad del directorio anterior y crea una entrada UEFI. No cambia
`BootOrder` ni el cargador por defecto.

```sh
nix shell nixpkgs#efibootmgr -c \
  sudo -E env "PATH=$PATH" ./scripts/install-esp.sh
```

Para arrancar libreowws solo en el siguiente reinicio:

```sh
BOOT_NEXT=1 nix shell nixpkgs#efibootmgr -c \
  sudo -E env "PATH=$PATH" ./scripts/install-esp.sh
```

Para cambiar el orden de arranque de forma permanente, usa
`SET_DEFAULT=1` solo despues de comprobar que libreowws funciona.

## Copiar a la ESP manualmente

Localiza la ESP:

```sh
lsblk -f
```

Ejemplo si esta montada en `/boot/efi`:

```sh
sudo mkdir -p /boot/efi/EFI/libreowws
sudo cp dist/libreowws.efi /boot/efi/EFI/libreowws/
sudo cp config/libreowws.cfg /boot/efi/EFI/libreowws/
```

Opcionalmente instala tambien el fallback del firmware:

```sh
sudo mkdir -p /boot/efi/EFI/BOOT
sudo cp dist/libreowws.efi /boot/efi/EFI/BOOT/BOOTX64.EFI
```

El fallback solo debe sobrescribirse si sabes lo que haces; puede reemplazar el
cargador de recuperacion que ya exista.

## Crear la entrada UEFI

Sustituye `/dev/sdX` y `1` por tu disco y numero de particion EFI:

```sh
sudo efibootmgr -c -d /dev/sdX -p 1 -L "libreowws" \
  -l '\EFI\libreowws\libreowws.efi'
```

Comprueba:

```sh
efibootmgr -v
```

Para ponerlo primero, usa el numero que muestre `efibootmgr`:

```sh
sudo efibootmgr -o 0001,0000
```

No borres las entradas anteriores hasta que todo funcione.

## Configurar

Edita la configuracion en:

```text
/boot/efi/EFI/libreowws/libreowws.cfg
```

Empieza con entradas conservadoras: Windows, tu cargador Linux actual y macOS si
aplica. Consulta [CONFIG.md](CONFIG.md).

## Probar sin tocar el arranque real

En QEMU:

```sh
./scripts/make-esp.sh
./scripts/run-qemu.sh
```

En hardware real, puedes arrancar libreowws desde la UEFI sin cambiar el orden
de arranque. Selecciona la entrada `libreowws` en el menu de arranque del
firmware.

## Secure Boot

Si Secure Boot esta activo, el firmware puede rechazar el binario sin firmar.
Opciones:

- desactivar Secure Boot;
- firmar `libreowws.efi` con tu propia clave y enrolarla;
- no instalar libreowws como entrada por defecto.

`libreowws` no incluye claves de Microsoft ni de terceros.

## Desinstalar

1. Elimina la entrada UEFI:

   ```sh
   sudo efibootmgr -b 0001 -B
   ```

2. Borra los archivos:

   ```sh
   sudo rm -rf /boot/efi/EFI/libreowws
   ```

3. Restaura el orden de arranque anterior si lo cambiaste.

## macOS

En un Mac Intel, la entrada de macOS ya existe en la NVRAM. No copies
`boot.efi` ni intentes leer APFS desde libreowws. Usa una entrada como:

```ini
[entry.macos]
title = macOS
nvram = macOS
```

No se soporta Apple Silicon.
