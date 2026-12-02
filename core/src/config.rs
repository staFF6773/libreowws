use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;

pub const MAX_CONFIG_BYTES: usize = 64 * 1024;
pub const MAX_ENTRIES: usize = 128;
pub const MAX_PATH_LEN: usize = 1024;
pub const MAX_CMDLINE_LEN: usize = 2048;
pub const MAX_TIMEOUT: u32 = 3600;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Config {
    pub menu: MenuConfig,
    pub entries: Vec<EntryConfig>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MenuConfig {
    pub title: String,
    pub timeout: u32,
    pub default: Option<String>,
}

impl Default for MenuConfig {
    fn default() -> Self {
        Self {
            title: "libreowws".to_string(),
            timeout: 5,
            default: None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EntryConfig {
    pub id: String,
    pub title: String,
    pub action: ActionConfig,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ActionConfig {
    File {
        path: String,
    },
    Nvram {
        name: String,
    },
    Linux {
        kernel: String,
        initrd: Option<String>,
        cmdline: String,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConfigError {
    pub line: usize,
    pub message: String,
}

impl ConfigError {
    fn new(line: usize, message: impl Into<String>) -> Self {
        Self {
            line,
            message: message.into(),
        }
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.line == 0 {
            write!(f, "{}", self.message)
        } else {
            write!(f, "linea {}: {}", self.line, self.message)
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum Section {
    Menu,
    Entry(PendingEntry),
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct PendingEntry {
    id: String,
    title: Option<String>,
    chainload: Option<String>,
    nvram: Option<String>,
    kernel: Option<String>,
    initrd: Option<String>,
    cmdline: Option<String>,
    line: usize,
}

impl PendingEntry {
    fn new(id: String, line: usize) -> Self {
        Self {
            id,
            title: None,
            chainload: None,
            nvram: None,
            kernel: None,
            initrd: None,
            cmdline: None,
            line,
        }
    }
}

pub fn parse(input: &str) -> Result<Config, ConfigError> {
    if input.len() > MAX_CONFIG_BYTES {
        return Err(ConfigError::new(
            0,
            "el archivo de configuracion es demasiado grande",
        ));
    }

    let mut config = Config::default();
    let mut section: Option<Section> = None;

    for (index, raw_line) in input.lines().enumerate() {
        let line_number = index + 1;
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }

        if let Some(name) = parse_section(line, line_number)? {
            flush_section(&mut config, section.take())?;
            if name.eq_ignore_ascii_case("menu") {
                section = Some(Section::Menu);
            } else if name
                .get(..6)
                .is_some_and(|prefix| prefix.eq_ignore_ascii_case("entry."))
            {
                if config.entries.len() >= MAX_ENTRIES {
                    return Err(ConfigError::new(
                        line_number,
                        "demasiadas entradas en la configuracion",
                    ));
                }
                let id = name[6..].trim();
                validate_id(id, line_number)?;
                if config
                    .entries
                    .iter()
                    .any(|entry| entry.id.eq_ignore_ascii_case(id))
                {
                    return Err(ConfigError::new(
                        line_number,
                        "identificador de entrada duplicado",
                    ));
                }
                section = Some(Section::Entry(PendingEntry::new(
                    id.to_string(),
                    line_number,
                )));
            } else {
                return Err(ConfigError::new(
                    line_number,
                    "seccion desconocida; usa [menu] o [entry.ID]",
                ));
            }
            continue;
        }

        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| ConfigError::new(line_number, "se esperaba una linea clave = valor"))?;
        let key = key.trim();
        let value = value.trim();
        if key.is_empty() {
            return Err(ConfigError::new(line_number, "clave vacia"));
        }

        match section.as_mut() {
            Some(Section::Menu) => apply_menu_key(&mut config.menu, key, value, line_number)?,
            Some(Section::Entry(entry)) => {
                apply_entry_key(entry, key, value, line_number)?;
            }
            None => {
                return Err(ConfigError::new(line_number, "clave fuera de una seccion"));
            }
        }
    }

    flush_section(&mut config, section.take())?;

    if let Some(default) = &config.menu.default {
        let found = config
            .entries
            .iter()
            .any(|entry| entry.id.eq_ignore_ascii_case(default));
        if !found {
            return Err(ConfigError::new(
                0,
                "la entrada por defecto no existe en la configuracion",
            ));
        }
    }

    Ok(config)
}

fn parse_section(line: &str, line_number: usize) -> Result<Option<&str>, ConfigError> {
    if line.starts_with('[') {
        if !line.ends_with(']') || line.len() < 3 {
            return Err(ConfigError::new(
                line_number,
                "seccion mal formada; se esperaba [nombre]",
            ));
        }
        Ok(Some(line[1..line.len() - 1].trim()))
    } else {
        Ok(None)
    }
}

fn apply_menu_key(
    menu: &mut MenuConfig,
    key: &str,
    value: &str,
    line_number: usize,
) -> Result<(), ConfigError> {
    if key.eq_ignore_ascii_case("title") {
        if value.is_empty() {
            return Err(ConfigError::new(
                line_number,
                "el titulo no puede estar vacio",
            ));
        }
        if value.chars().count() > 80 {
            return Err(ConfigError::new(
                line_number,
                "el titulo es demasiado largo",
            ));
        }
        menu.title = value.to_string();
    } else if key.eq_ignore_ascii_case("timeout") {
        let timeout: u32 = value
            .parse()
            .map_err(|_| ConfigError::new(line_number, "timeout debe ser un numero entero"))?;
        if timeout > MAX_TIMEOUT {
            return Err(ConfigError::new(
                line_number,
                "timeout fuera de rango (0..=3600)",
            ));
        }
        menu.timeout = timeout;
    } else if key.eq_ignore_ascii_case("default") {
        if value.is_empty() {
            return Err(ConfigError::new(
                line_number,
                "default no puede estar vacio",
            ));
        }
        menu.default = Some(value.to_string());
    } else {
        return Err(ConfigError::new(line_number, "clave desconocida en [menu]"));
    }
    Ok(())
}

fn apply_entry_key(
    entry: &mut PendingEntry,
    key: &str,
    value: &str,
    line_number: usize,
) -> Result<(), ConfigError> {
    if key.eq_ignore_ascii_case("title") {
        if value.is_empty() {
            return Err(ConfigError::new(
                line_number,
                "el titulo no puede estar vacio",
            ));
        }
        if value.chars().count() > 120 {
            return Err(ConfigError::new(
                line_number,
                "el titulo es demasiado largo",
            ));
        }
        entry.title = Some(value.to_string());
    } else if key.eq_ignore_ascii_case("chainload") {
        entry.chainload = Some(normalize_path(value, line_number)?);
    } else if key.eq_ignore_ascii_case("nvram") {
        if value.is_empty() || value.chars().count() > 64 || value.contains('\0') {
            return Err(ConfigError::new(
                line_number,
                "nvram debe contener un nombre de 1 a 64 caracteres sin NUL",
            ));
        }
        entry.nvram = Some(value.to_string());
    } else if key.eq_ignore_ascii_case("kernel") {
        entry.kernel = Some(normalize_path(value, line_number)?);
    } else if key.eq_ignore_ascii_case("initrd") {
        entry.initrd = Some(normalize_path(value, line_number)?);
    } else if key.eq_ignore_ascii_case("cmdline") {
        if value.contains('\0') {
            return Err(ConfigError::new(line_number, "cmdline contiene un NUL"));
        }
        if value.chars().count() > MAX_CMDLINE_LEN {
            return Err(ConfigError::new(line_number, "cmdline es demasiado larga"));
        }
        entry.cmdline = Some(value.to_string());
    } else {
        return Err(ConfigError::new(
            line_number,
            "clave desconocida en una entrada",
        ));
    }
    Ok(())
}

fn flush_section(config: &mut Config, section: Option<Section>) -> Result<(), ConfigError> {
    let Some(Section::Entry(pending)) = section else {
        return Ok(());
    };

    let title = pending.title.unwrap_or_else(|| pending.id.clone());
    let methods = usize::from(pending.chainload.is_some())
        + usize::from(pending.nvram.is_some())
        + usize::from(pending.kernel.is_some());

    if methods == 0 {
        return Err(ConfigError::new(
            pending.line,
            "la entrada necesita chainload, nvram o kernel",
        ));
    }
    if methods > 1 {
        return Err(ConfigError::new(
            pending.line,
            "la entrada solo puede definir un metodo de arranque",
        ));
    }

    let action = if let Some(path) = pending.chainload {
        if pending.initrd.is_some() || pending.cmdline.is_some() {
            return Err(ConfigError::new(
                pending.line,
                "initrd y cmdline solo se usan con kernel",
            ));
        }
        ActionConfig::File { path }
    } else if let Some(name) = pending.nvram {
        if pending.initrd.is_some() || pending.cmdline.is_some() {
            return Err(ConfigError::new(
                pending.line,
                "initrd y cmdline solo se usan con kernel",
            ));
        }
        ActionConfig::Nvram { name }
    } else {
        let kernel = pending.kernel.expect("kernel checked above");
        ActionConfig::Linux {
            kernel,
            initrd: pending.initrd,
            cmdline: pending.cmdline.unwrap_or_default(),
        }
    };

    config.entries.push(EntryConfig {
        id: pending.id,
        title,
        action,
    });
    Ok(())
}

fn validate_id(id: &str, line_number: usize) -> Result<(), ConfigError> {
    if id.is_empty() || id.chars().count() > 64 {
        return Err(ConfigError::new(
            line_number,
            "el identificador debe tener entre 1 y 64 caracteres",
        ));
    }
    if !id
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    {
        return Err(ConfigError::new(
            line_number,
            "el identificador solo admite letras, numeros, -, _ y .",
        ));
    }
    Ok(())
}

fn normalize_path(value: &str, line_number: usize) -> Result<String, ConfigError> {
    if value.is_empty() {
        return Err(ConfigError::new(
            line_number,
            "la ruta no puede estar vacia",
        ));
    }
    if value.chars().count() > MAX_PATH_LEN {
        return Err(ConfigError::new(line_number, "la ruta es demasiado larga"));
    }
    if value.contains('\0') {
        return Err(ConfigError::new(line_number, "la ruta contiene un NUL"));
    }

    let mut path = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '/' => path.push('\\'),
            _ => path.push(ch),
        }
    }
    if !path.starts_with('\\') {
        return Err(ConfigError::new(
            line_number,
            "la ruta debe ser absoluta dentro de la ESP y empezar por \\",
        ));
    }

    for component in path.split('\\') {
        if component == ".." {
            return Err(ConfigError::new(
                line_number,
                "la ruta no puede contener ..",
            ));
        }
    }

    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_complete_config() {
        let input = r#"
# libreowws
[menu]
title = Mi equipo
timeout = 12
default = linux

[entry.linux]
title = Linux
kernel = /EFI/libreowws/vmlinuz
initrd = /EFI/libreowws/initrd.img
cmdline = root=PARTUUID=1234 ro quiet

[entry.windows]
chainload = \EFI\Microsoft\Boot\bootmgfw.efi

[entry.macos]
title = macOS
nvram = Apple Boot
"#;
        let config = parse(input).unwrap();
        assert_eq!(config.menu.title, "Mi equipo");
        assert_eq!(config.menu.timeout, 12);
        assert_eq!(config.menu.default.as_deref(), Some("linux"));
        assert_eq!(config.entries.len(), 3);
        assert_eq!(
            config.entries[0].action,
            ActionConfig::Linux {
                kernel: "\\EFI\\libreowws\\vmlinuz".into(),
                initrd: Some("\\EFI\\libreowws\\initrd.img".into()),
                cmdline: "root=PARTUUID=1234 ro quiet".into(),
            }
        );
        assert_eq!(
            config.entries[1].action,
            ActionConfig::File {
                path: "\\EFI\\Microsoft\\Boot\\bootmgfw.efi".into()
            }
        );
        assert_eq!(
            config.entries[2].action,
            ActionConfig::Nvram {
                name: "Apple Boot".into()
            }
        );
    }

    #[test]
    fn rejects_unknown_keys() {
        let err = parse("[menu]\nfoo = bar\n").unwrap_err();
        assert_eq!(err.line, 2);
    }

    #[test]
    fn rejects_duplicate_ids_case_insensitively() {
        let input = "[entry.Linux]\nchainload=\\a.efi\n[entry.linux]\nchainload=\\b.efi\n";
        assert!(parse(input).is_err());
    }

    #[test]
    fn rejects_multiple_boot_methods() {
        let input = "[entry.x]\nchainload=\\a.efi\nkernel=\\b\n";
        assert!(parse(input).is_err());
    }

    #[test]
    fn rejects_missing_default() {
        let input = "[menu]\ndefault=nope\n[entry.x]\nchainload=\\a.efi\n";
        assert!(parse(input).is_err());
    }

    #[test]
    fn rejects_parent_traversal() {
        let input = "[entry.x]\nchainload=\\EFI\\..\\evil.efi\n";
        assert!(parse(input).is_err());
    }

    #[test]
    fn accepts_empty_config() {
        let config = parse("").unwrap();
        assert!(config.entries.is_empty());
        assert_eq!(config.menu.timeout, 5);
    }

    #[test]
    fn allows_timeout_zero() {
        let config = parse("[menu]\ntimeout=0\n").unwrap();
        assert_eq!(config.menu.timeout, 0);
    }
}
