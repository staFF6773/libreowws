use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use crate::config::{ActionConfig, EntryConfig};
use crate::device_path;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EntryOrigin {
    Config,
    Nvram,
    Esp,
}

impl EntryOrigin {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Config => "CFG",
            Self::Nvram => "UEFI",
            Self::Esp => "ESP",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BootAction {
    File {
        path: String,
    },
    Nvram {
        index: u16,
        device_path: Vec<u8>,
        optional_data: Vec<u8>,
    },
    NvramName {
        name: String,
    },
    Linux {
        kernel: String,
        initrd: Option<String>,
        cmdline: String,
    },
    Unavailable {
        reason: String,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BootEntry {
    pub id: Option<String>,
    pub title: String,
    pub origin: EntryOrigin,
    pub action: BootAction,
}

impl BootEntry {
    pub fn from_config(entry: &EntryConfig) -> Self {
        let action = match &entry.action {
            ActionConfig::File { path } => BootAction::File { path: path.clone() },
            ActionConfig::Nvram { name } => BootAction::NvramName { name: name.clone() },
            ActionConfig::Linux {
                kernel,
                initrd,
                cmdline,
            } => BootAction::Linux {
                kernel: kernel.clone(),
                initrd: initrd.clone(),
                cmdline: cmdline.clone(),
            },
        };

        Self {
            id: Some(entry.id.clone()),
            title: entry.title.clone(),
            origin: EntryOrigin::Config,
            action,
        }
    }

    pub fn loader_path(&self) -> Option<String> {
        match &self.action {
            BootAction::File { path } => Some(path.clone()),
            BootAction::Nvram { device_path, .. } => device_path::file_path(device_path),
            BootAction::Linux { kernel, .. } => Some(kernel.clone()),
            BootAction::NvramName { .. } | BootAction::Unavailable { .. } => None,
        }
    }

    pub fn same_loader(&self, other: &Self) -> bool {
        match (&self.action, &other.action) {
            (
                BootAction::Nvram {
                    device_path: left_path,
                    optional_data: left_options,
                    ..
                },
                BootAction::Nvram {
                    device_path: right_path,
                    optional_data: right_options,
                    ..
                },
            ) => left_path == right_path && left_options == right_options,
            (BootAction::Unavailable { .. }, _) | (_, BootAction::Unavailable { .. }) => false,
            (BootAction::NvramName { .. }, _) | (_, BootAction::NvramName { .. }) => false,
            _ => match (self.loader_path(), other.loader_path()) {
                (Some(left), Some(right)) => device_path::paths_equal(&left, &right),
                _ => false,
            },
        }
    }
}

impl fmt::Display for BootEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}", self.origin.label(), self.title)
    }
}

pub fn merge_entries(configured: Vec<BootEntry>, autodetected: Vec<BootEntry>) -> Vec<BootEntry> {
    let mut merged = configured;
    for entry in autodetected {
        if merged.iter().any(|existing| existing.same_loader(&entry)) {
            continue;
        }
        merged.push(entry);
    }
    merged
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    fn file_entry(title: &str, path: &str) -> BootEntry {
        BootEntry {
            id: None,
            title: title.into(),
            origin: EntryOrigin::Esp,
            action: BootAction::File { path: path.into() },
        }
    }

    #[test]
    fn deduplicates_identical_loaders() {
        let configured = vec![file_entry(
            "Windows",
            "\\EFI\\Microsoft\\Boot\\bootmgfw.efi",
        )];
        let auto = vec![file_entry(
            "Windows Boot Manager",
            "/efi/microsoft/boot/BOOTMGFW.EFI",
        )];
        let merged = merge_entries(configured, auto);
        assert_eq!(merged.len(), 1);
    }

    #[test]
    fn keeps_distinct_nvram_options() {
        let make = |data: &[u8]| BootEntry {
            id: None,
            title: "Entry".into(),
            origin: EntryOrigin::Nvram,
            action: BootAction::Nvram {
                index: 1,
                device_path: vec![0x7f, 0xff, 4, 0],
                optional_data: data.to_vec(),
            },
        };
        let merged = merge_entries(vec![make(b"a")], vec![make(b"b")]);
        assert_eq!(merged.len(), 2);
    }
}
