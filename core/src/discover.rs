use alloc::format;
use alloc::vec::Vec;

use crate::config::Config;
use crate::entry::{BootAction, BootEntry, EntryOrigin, merge_entries};

pub fn build_entries(
    config: &Config,
    nvram_entries: Vec<BootEntry>,
    esp_entries: Vec<BootEntry>,
) -> Vec<BootEntry> {
    let mut configured: Vec<BootEntry> =
        config.entries.iter().map(BootEntry::from_config).collect();

    resolve_nvram_names(&mut configured, &nvram_entries);

    let merged = merge_entries(configured, nvram_entries);
    merge_entries(merged, esp_entries)
}

fn resolve_nvram_names(entries: &mut [BootEntry], nvram_entries: &[BootEntry]) {
    for entry in entries.iter_mut() {
        let BootAction::NvramName { name } = &entry.action else {
            continue;
        };

        let needle = name.to_ascii_lowercase();
        if let Some(found) = nvram_entries.iter().find(|candidate| {
            candidate.title.to_ascii_lowercase().contains(&needle)
                || candidate
                    .loader_path()
                    .is_some_and(|path| path.to_ascii_lowercase().contains(&needle))
        }) {
            entry.action = found.action.clone();
            entry.origin = EntryOrigin::Nvram;
        } else {
            entry.action = BootAction::Unavailable {
                reason: format!("no se encontro la entrada NVRAM \"{name}\""),
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{ActionConfig, EntryConfig, MenuConfig};
    use alloc::vec;

    fn nvram_entry(title: &str) -> BootEntry {
        BootEntry {
            id: None,
            title: title.into(),
            origin: EntryOrigin::Nvram,
            action: BootAction::Nvram {
                index: 1,
                device_path: vec![0x04, 0x04, 8, 0, b'a', 0, 0, 0, 0x7f, 0xff, 4, 0],
                optional_data: Vec::new(),
            },
        }
    }

    #[test]
    fn resolves_nvram_by_title() {
        let config = Config {
            menu: MenuConfig::default(),
            entries: vec![EntryConfig {
                id: "mac".into(),
                title: "macOS".into(),
                action: ActionConfig::Nvram {
                    name: "Apple".into(),
                },
            }],
        };
        let entries = build_entries(&config, vec![nvram_entry("Apple Boot")], vec![]);
        assert_eq!(entries[0].origin, EntryOrigin::Nvram);
        assert!(matches!(entries[0].action, BootAction::Nvram { .. }));
    }

    #[test]
    fn unresolved_nvram_is_unavailable() {
        let config = Config {
            menu: MenuConfig::default(),
            entries: vec![EntryConfig {
                id: "mac".into(),
                title: "macOS".into(),
                action: ActionConfig::Nvram {
                    name: "Apple".into(),
                },
            }],
        };
        let entries = build_entries(&config, vec![], vec![]);
        assert!(matches!(entries[0].action, BootAction::Unavailable { .. }));
    }

    #[test]
    fn config_entries_come_first() {
        let config = Config {
            menu: MenuConfig::default(),
            entries: vec![EntryConfig {
                id: "win".into(),
                title: "Windows".into(),
                action: ActionConfig::File {
                    path: "\\EFI\\Microsoft\\Boot\\bootmgfw.efi".into(),
                },
            }],
        };
        let esp = vec![BootEntry {
            id: None,
            title: "Windows Boot Manager".into(),
            origin: EntryOrigin::Esp,
            action: BootAction::File {
                path: "\\EFI\\Microsoft\\Boot\\bootmgfw.efi".into(),
            },
        }];
        let entries = build_entries(&config, vec![], esp);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].origin, EntryOrigin::Config);
    }
}
