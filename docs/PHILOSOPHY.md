# Filosofia

`libreowws` parte de una idea sencilla: un gestor de arranque debe ser pequeno,
comprensible y reemplazable. No necesita un sistema operativo propio, ni red, ni
un lenguaje de scripting completo.

## Principios

### Software libre

El proyecto se distribuye bajo GPL-3.0-or-later. Cualquiera puede estudiar,
modificar y redistribuir el codigo, siempre que las versiones derivadas mantengan
las mismas libertades.

### Superficie minima

Cada linea de codigo de un gestor de arranque se ejecuta antes de que el sistema
operativo pueda defenderse. Por eso:

- no hay interprete de scripts;
- no hay red;
- no hay telemetria;
- no hay actualizaciones automaticas;
- no hay drivers propios si el firmware ya ofrece un protocolo;
- no se enlazan bibliotecas innecesarias.

### Depender del firmware, no reemplazarlo

UEFI ya ofrece acceso a FAT32, carga de imagenes y variables NVRAM. `libreowws`
usa esos protocolos en lugar de reimplementar un stack de disco. Esto reduce el
codigo, pero tambien hereda los bugs del firmware. Es un intercambio consciente:
menos codigo propio, mas dependencia de la plataforma.

### Sin confianza implicita

No se incluyen claves de Microsoft ni de terceros. No se firma nada
automaticamente. No se ocultan cadenas de arranque. Si Secure Boot esta activo,
el usuario decide si firma el binario con su propia clave o desactiva Secure
Boot.

### Reproducibilidad

- Toolchain fijado en `rust-toolchain.toml`.
- `Cargo.lock` versionado.
- Dependencias minimas y auditables.
- Build documentado para rustup y Nix.
- Perfil release con LTO, `strip` y `panic = "abort"` para reducir el binario.

### Recuperacion primero

`libreowws` no modifica la configuracion ni las entradas NVRAM existentes. Si una
entrada falla, se muestra el error y se vuelve al menu. `Esc` devuelve el control
al firmware. El usuario puede conservar una entrada de recuperacion.

### Documentar los limites

Un proyecto de arranque debe decir claramente lo que no hace. Las limitaciones
de macOS, Secure Boot, sistemas de archivos y hardware real estan en
[LIMITATIONS.md](LIMITATIONS.md).

## Relacion con libreboot

La inspiracion es filosofica, no tecnica:

- libreboot busca firmware libre y auditable;
- libreowws busca un gestor de arranque libre, pequeno y auditable.

`libreowws` no es un payload de libreboot en esta version. Funciona como
aplicacion EFI en la ESP. Una integracion futura como payload de coreboot
requeriria un backend distinto, sin `SimpleFileSystem` de UEFI y con acceso
directo al hardware o a un coreboot payload API.

## Que no es

- No es un reemplazo completo de GRUB.
- No es un bootloader BIOS.
- No es un gestor grafico.
- No es una herramienta de hacking de Secure Boot.
- No es un proyecto de virtualizacion.
