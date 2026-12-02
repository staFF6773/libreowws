# Arquitectura

## Objetivo

`libreowws` es una aplicacion EFI que ocupa el lugar de un gestor de arranque
como GRUB, pero con una superficie mucho menor:

- no implementa su propio sistema de archivos;
- no implementa su propio stack de disco;
- no implementa su propio protocolo de red;
- delega en los protocolos UEFI del firmware.

Esto lo hace pequeno y facil de auditar, a cambio de depender de las
capacidades del firmware.

## Capas

```text
src/main.rs          entrada #[entry], bucle de menu y teclado
src/boot.rs          LoadImage / StartImage y arranque Linux
src/device.rs        device paths y rutas relativas a la ESP
src/discovery.rs     BootOrder, Boot#### y candidatos de la ESP
src/fs.rs            lectura de archivos FAT32 via Simple File System
src/ui.rs            consola de texto y dibujo del menu
src/error.rs         errores de la aplicacion

core/                logica sin dependencias UEFI
core/src/config.rs   parser INI y validacion
core/src/entry.rs    modelo de entradas y deduplicacion
core/src/discover.rs mezcla de configuracion + autodeteccion
core/src/menu.rs     seleccion, navegacion y timeout
core/src/device_path.rs lectura de device paths y rutas
```

La separacion permite ejecutar `cargo test -p libreowws-core` en Linux sin
arrancar UEFI.

## Flujo de arranque

1. El firmware carga `\EFI\libreowws\libreowws.efi`.
2. `uefi::helpers::init()` inicializa el allocator y el logger.
3. `fs::load_config()` busca y parsea `libreowws.cfg`.
4. `discovery::collect_nvram()` lee `BootOrder` y cada variable `Boot####`.
5. `discovery::collect_esp()` comprueba rutas conocidas en la ESP.
6. `core::discover::build_entries()` resuelve entradas `nvram = ...`, mezcla
   configuracion y autodeteccion y elimina duplicados por cargador.
7. Se dibuja el menu y se espera teclado o timeout.
8. Al arrancar:
   - una entrada de configuracion o ESP usa `LoadImage` con el device path
     completo construido desde la ESP actual;
   - una entrada NVRAM usa su device path y sus datos opcionales;
   - una entrada Linux carga el kernel EFI stub y le pasa `cmdline` e
     `initrd=` como load options UCS-2.

## Deteccion NVRAM

`BootOrder` es un array de indices `u16`. Para cada indice se lee la variable
`Boot####` y se parsea `EFI_LOAD_OPTION`:

```text
UINT32 Attributes
UINT16 FilePathListLength
CHAR16 Description[]
EFI_DEVICE_PATH_PROTOCOL FilePathList
UINT8 OptionalData[]
```

Se descartan:

- entradas inactivas;
- entradas sin device path valido;
- la propia entrada de libreowws;
- descripciones que contienen `libreowws`.

Si `BootOrder` no existe, se enumeran las variables globales y se buscan nombres
`BootXXXX`.

## Chainload

`LoadImage` recibe un device path completo. Para archivos de la ESP actual se
toma el device path de libreowws, se elimina el nodo de archivo y se anade el
nuevo `FilePath`. Asi no se asume que la ESP sea `fs0:` ni se hardcodea un disco.

Despues de cargar una imagen NVRAM se copian sus `OptionalData` al protocolo
`LoadedImage` antes de `StartImage`, para no perder opciones como las de Windows.

## Arranque Linux directo

El kernel debe ser un binario PE/COFF con EFI stub. `libreowws` construye:

```text
<cmdline> initrd=\EFI\libreowws\initrd.img
```

y lo pasa como load options UCS-2. El stub EFI del kernel se encarga de cargar
el initrd desde la misma ESP. Esto solo funciona si kernel e initrd estan en
FAT32 y son accesibles por el firmware.

No se usa el protocolo de handover de Linux ni se implementan drivers ext4 o
btrfs en esta version.

## macOS

En Macs Intel, macOS se arranca mediante una entrada UEFI/NVRAM que apunta a
`boot.efi`. `libreowws` no lee APFS ni HFS+; solo reutiliza la entrada que ya
conoce el firmware. Por eso el soporte depende del hardware Apple y no se puede
probar en QEMU.

Apple Silicon no arranca mediante UEFI de la misma forma y queda fuera de este
proyecto.

## Errores y recuperacion

- Si falla la carga, se muestra el error y se vuelve al menu.
- `Esc` o `q` devuelve el control al firmware.
- `r` reinicia el equipo.
- La configuracion no se modifica nunca desde libreowws.

## Pruebas

- Tests de host para parser, menu, deduplicacion y device paths.
- QEMU/OVMF para arranque, menu, timeout y chainload.
- Payload EFI de prueba que imprime un marcador y devuelve el control.
- Arranque directo de un kernel Linux real con initrd en la ESP.

Ver [TESTING.md](TESTING.md).
