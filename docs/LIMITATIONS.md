# Limitaciones

## Firmware

- Solo UEFI x86_64.
- No hay soporte BIOS legacy/MBR.
- No es un payload de coreboot/libreboot. Es una aplicacion EFI que puede
  colocarse en la ESP de un sistema con UEFI. Integrarlo como payload de una
  ROM coreboot requeriria trabajo adicional y depende de la placa.
- No se implementan drivers de disco propios: se usan los protocolos del
  firmware.
- Algunos firmwares tienen implementaciones incompletas o bugs en
  `SimpleFileSystem`, `LoadImage` o variables NVRAM.

## Sistemas de archivos

- Solo se lee FAT12/16/32 a traves de `EFI_SIMPLE_FILE_SYSTEM_PROTOCOL`.
- No se leen kernels ni initrds en ext4, btrfs, XFS, ZFS, APFS o HFS+.
- Para Linux se puede:
  - hacer chainload de GRUB/systemd-boot desde la ESP;
  - arrancar un kernel EFI stub que este en la ESP junto con su initrd.
- Para macOS se depende de la entrada NVRAM creada por Apple; no se interpreta
  APFS/HFS+.

## macOS

- Solo Macs Intel que arrancan mediante UEFI.
- Apple Silicon no usa el mismo modelo de arranque UEFI y no esta soportado.
- No se soporta Hackintosh.
- No se puede probar macOS en QEMU de forma legal/realista; la logica de
  deteccion y chainload debe validarse en hardware Apple.
- Las entradas Apple pueden usar nodos de device path propietarios. Si
  `LoadImage` falla, libreowws muestra el error; no hay fallback automatico a
  `BootNext`.

## Windows

- Se hace chainload de `bootmgfw.efi` o de la entrada NVRAM existente.
- No se modifica la BCD de Windows.
- Secure Boot puede bloquear el chainload si el binario no esta firmado.
- No se ha probado con una instalacion real de Windows en este entorno; la
  ruta de chainload se valido con un payload EFI y con entradas NVRAM de OVMF.

## Linux

- El arranque directo requiere un kernel con EFI stub.
- El initrd debe estar en la misma ESP FAT32.
- No se soportan kernels comprimidos en formatos que no sean PE/COFF con stub.
- No se soportan initrds multiples ni microcodigo separado en esta version.
- `cmdline` no admite comillas ni rutas con espacios para `initrd`.
- No se leen entradas de systemd-boot ni GRUB para importarlas; solo se
  detectan sus cargadores si estan en rutas conocidas o en NVRAM.

## Seguridad

- No hay verificacion de firmas.
- No hay contrasena de arranque.
- No hay medicion TPM.
- No hay integracion con Secure Boot.
- Cualquiera con acceso de escritura a la ESP puede modificar el binario o la
  configuracion.
- No hay red, telemetria ni actualizaciones automaticas.

## Interfaz

- Menu de texto usando la consola del firmware.
- No hay temas, raton, imagenes ni resolucion grafica propia.
- El menu asume una consola de al menos 80 columnas para que se vea bien.
- Los titulos largos se truncan.

## Estado de pruebas

Validado en QEMU/OVMF:

- arranque de libreowws;
- lectura de configuracion INI;
- menu, seleccion y timeout;
- deteccion de entradas NVRAM;
- chainload de un payload EFI;
- arranque directo de Linux 7.2.9 con initrd de NixOS.

No validado en hardware real:

- Windows;
- macOS Intel;
- Secure Boot;
- firmware de portatiles/placas concretas;
- libreboot/coreboot.
