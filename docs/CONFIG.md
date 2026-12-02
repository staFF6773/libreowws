# Configuracion

## Ubicacion

Se busca en este orden:

1. `\EFI\libreowws\libreowws.cfg`
2. `\EFI\BOOT\libreowws.cfg`
3. `\libreowws.cfg`

Si no existe ninguno, se usa el modo automatico: entradas NVRAM y candidatos
conocidos de la ESP.

El archivo debe ser UTF-8 y no superar 64 KiB.

## Formato

Es un INI sencillo:

- secciones entre corchetes;
- `clave = valor`;
- lineas vacias y lineas que empiezan por `#` o `;` se ignoran;
- no hay comentarios al final de linea;
- las claves no distinguen mayusculas de minusculas;
- las rutas usan `\` o `/`; se normalizan a `\`;
- las rutas deben ser absolutas dentro de la ESP.

## Seccion [menu]

| Clave | Obligatoria | Descripcion |
| --- | --- | --- |
| `title` | No | Titulo mostrado en el menu. Maximo 80 caracteres. |
| `timeout` | No | Segundos antes de arrancar. `0` desactiva el timeout. Maximo 3600. Por defecto 5. |
| `default` | No | ID de la entrada por defecto. Si no existe, se usa la primera. |

## Entradas

Cada seccion `[entry.ID]` necesita exactamente uno de estos metodos:

| Clave | Descripcion |
| --- | --- |
| `chainload` | Ruta a una imagen EFI en la ESP. |
| `nvram` | Texto que debe aparecer en el nombre de una entrada NVRAM. |
| `kernel` | Ruta a un kernel Linux con EFI stub. |

Claves opcionales:

| Clave | Aplica a | Descripcion |
| --- | --- | --- |
| `title` | Todas | Texto visible. Si falta, se usa el ID. |
| `initrd` | `kernel` | Ruta al initrd en la ESP. |
| `cmdline` | `kernel` | Linea de comandos del kernel. |

No se permite combinar `chainload`, `nvram` y `kernel` en la misma entrada.
`initrd` y `cmdline` solo son validos con `kernel`.

## Ejemplos

### Chainload de Windows

```ini
[entry.windows]
title = Windows
chainload = \EFI\Microsoft\Boot\bootmgfw.efi
```

### Chainload de GRUB Linux

```ini
[entry.linux]
title = Linux
chainload = \EFI\Linux\grubx64.efi
```

### Entrada NVRAM de macOS

```ini
[entry.macos]
title = macOS
nvram = macOS
```

La coincidencia no distingue mayusculas y busca el texto dentro del nombre de la
entrada NVRAM. Si no se encuentra, la entrada aparece como no disponible.

### Kernel Linux en la ESP

```ini
[entry.linux-esp]
title = Linux (kernel en ESP)
kernel = \EFI\libreowws\vmlinuz
initrd = \EFI\libreowws\initrd.img
cmdline = root=PARTUUID=00000000-0000-0000-0000-000000000000 ro quiet
```

El kernel debe tener EFI stub y el initrd debe estar en la misma ESP FAT32. Si
`cmdline` ya contiene `initrd=`, libreowws no lo anade otra vez.

### Entrada por defecto

```ini
[menu]
timeout = 8
default = windows
```

`default` debe coincidir con el ID de una entrada, no con el titulo.

## Diagnostico

Si el archivo no existe, el menu lo indica en el titulo como
`libreowws (modo automatico)`.

Si el archivo existe pero es invalido, libreowws muestra el numero de linea y
el error, y se detiene. Corrige el archivo y reinicia.

## Seguridad de la configuracion

La configuracion no se valida criptograficamente. Cualquiera con acceso de
escritura a la ESP puede cambiarla. Si necesitas integridad, usa Secure Boot con
un binario firmado o verifica la ESP desde el sistema operativo.
