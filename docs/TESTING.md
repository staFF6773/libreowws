# Pruebas

## Tests de host

La logica de `core/` no depende de UEFI y se prueba en Linux:

```sh
nix-shell -p gcc --run 'cargo test -p libreowws-core'
```

Resultado esperado:

```text
20 passed; 0 failed
```

Cubre:

- parser INI;
- validacion de rutas y claves;
- deteccion de metodos de arranque incompatibles;
- deduplicacion de entradas;
- navegacion, timeout y entrada por defecto;
- comparacion y extraccion de rutas en device paths.

## Build UEFI

```sh
./scripts/build.sh
```

Comprueba que no hay warnings y que existe:

```text
dist/libreowws.efi
```

## Payload de prueba

El payload vive en `tests/payload/`. Imprime un marcador y devuelve el control.

```sh
BUILD_PAYLOAD=1 ./scripts/build.sh
```

## QEMU con OVMF

Crear una ESP de prueba:

```sh
CONFIG=tests/qemu.cfg ./scripts/make-esp.sh
```

Arrancar:

```sh
OVMF_FD=/ruta/OVMF.fd ./scripts/run-qemu.sh
```

En NixOS, el script puede encontrar OVMF solo. Si no, construye el paquete
correcto:

```sh
nix build --no-link --print-out-paths nixpkgs#OVMF.fd
```

No uses el paquete `nixpkgs#OVMF` generico para `-bios`; usa `OVMF.fd`.

## Prueba de chainload

`tests/qemu.cfg` define una entrada `payload` que apunta a
`\EFI\test\payload.efi`. Con `timeout = 3` y `default = payload`, QEMU debe
mostrar el menu y luego el payload.

Verificacion visual con el monitor de QEMU:

```text
screendump /tmp/libreowws-menu.ppm
screendump /tmp/libreowws-payload.ppm
```

En esta sesion se verifico:

- menu con entradas de configuracion y NVRAM;
- chainload correcto;
- mensaje `LIBREOWWS TEST PAYLOAD OK`.

## Prueba de arranque Linux directo

Se creo una ESP de 192 MiB con:

- `\EFI\libreowws\libreowws.efi`
- `\EFI\libreowws\libreowws.cfg`
- `\EFI\libreowws\vmlinuz`
- `\EFI\libreowws\initrd`

Configuracion:

```ini
[menu]
title = libreowws Linux test
timeout = 2
default = linux

[entry.linux]
title = Linux directo
kernel = \EFI\libreowws\vmlinuz
initrd = \EFI\libreowws\initrd
cmdline = console=ttyS0 panic=5 rd.debug
```

Arranque:

```sh
qemu-system-x86_64 \
  -bios /ruta/OVMF.fd \
  -m 1024 \
  -drive format=raw,file=dist/linux-esp.img \
  -display none \
  -serial stdio \
  -no-reboot
```

Resultado observado:

- el kernel Linux 7.2.9 arranca;
- el initrd se carga desde la ESP;
- systemd inicia desde el initrd de NixOS;
- el arranque se detiene esperando el dispositivo raiz, que no existe en esta
  prueba. Eso es esperado: solo se valida la cadena libreowws -> EFI stub ->
  kernel -> initrd.

## Prueba manual en hardware

1. Copia el binario y la configuracion a la ESP.
2. Crea la entrada UEFI.
3. Arranca desde el menu del firmware.
4. Prueba primero una entrada de chainload que ya funcione.
5. Prueba el arranque directo de Linux solo si el kernel y el initrd estan en la
   ESP.
6. Conserva una entrada de recuperacion.

## Lo que falta probar

- Windows real.
- macOS Intel real.
- Secure Boot con firma propia.
- Hardware con firmware AMI/Phoenix/Insyde variado.
- Integracion como payload de coreboot/libreboot.
