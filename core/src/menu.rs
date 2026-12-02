use alloc::string::String;
use alloc::vec::Vec;

use crate::config::MenuConfig;
use crate::entry::BootEntry;

#[derive(Clone, Debug)]
pub struct MenuState {
    entries: Vec<BootEntry>,
    selected: usize,
    title: String,
    remaining: u32,
    timeout_active: bool,
}

impl MenuState {
    pub fn new(config: &MenuConfig, entries: Vec<BootEntry>) -> Self {
        let default_index = config
            .default
            .as_ref()
            .and_then(|default| {
                entries.iter().position(|entry| {
                    entry
                        .id
                        .as_deref()
                        .is_some_and(|id| id.eq_ignore_ascii_case(default))
                        || entry.title.eq_ignore_ascii_case(default)
                })
            })
            .unwrap_or(0);

        Self {
            entries,
            selected: default_index,
            title: config.title.clone(),
            remaining: config.timeout,
            timeout_active: config.timeout > 0,
        }
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn entries(&self) -> &[BootEntry] {
        &self.entries
    }

    pub fn selected_index(&self) -> usize {
        self.selected
    }

    pub fn selected_entry(&self) -> Option<&BootEntry> {
        self.entries.get(self.selected)
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn remaining(&self) -> Option<u32> {
        self.timeout_active.then_some(self.remaining)
    }

    pub fn move_up(&mut self) {
        if self.entries.is_empty() {
            return;
        }
        self.selected = if self.selected == 0 {
            self.entries.len() - 1
        } else {
            self.selected - 1
        };
        self.cancel_timeout();
    }

    pub fn move_down(&mut self) {
        if self.entries.is_empty() {
            return;
        }
        self.selected = (self.selected + 1) % self.entries.len();
        self.cancel_timeout();
    }

    pub fn select(&mut self, index: usize) {
        if index < self.entries.len() {
            self.selected = index;
            self.cancel_timeout();
        }
    }

    pub fn cancel_timeout(&mut self) {
        self.timeout_active = false;
    }

    pub fn tick_timeout(&mut self) -> bool {
        if !self.timeout_active {
            return false;
        }
        if self.remaining > 0 {
            self.remaining -= 1;
        }
        if self.remaining == 0 {
            self.timeout_active = false;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::MenuConfig;
    use crate::entry::{BootAction, BootEntry, EntryOrigin};

    fn entry(title: &str) -> BootEntry {
        BootEntry {
            id: Some(title.into()),
            title: title.into(),
            origin: EntryOrigin::Config,
            action: BootAction::File {
                path: format!("\\{title}.efi"),
            },
        }
    }

    #[test]
    fn wraps_navigation() {
        let mut menu = MenuState::new(
            &MenuConfig::default(),
            vec![entry("a"), entry("b"), entry("c")],
        );
        menu.move_up();
        assert_eq!(menu.selected_index(), 2);
        menu.move_down();
        assert_eq!(menu.selected_index(), 0);
    }

    #[test]
    fn defaults_by_id() {
        let config = MenuConfig {
            default: Some("b".into()),
            ..MenuConfig::default()
        };
        let menu = MenuState::new(&config, vec![entry("a"), entry("b")]);
        assert_eq!(menu.selected_index(), 1);
    }

    #[test]
    fn counts_down_and_expires() {
        let config = MenuConfig {
            timeout: 2,
            ..MenuConfig::default()
        };
        let mut menu = MenuState::new(&config, vec![entry("a")]);
        assert!(!menu.tick_timeout());
        assert_eq!(menu.remaining(), Some(1));
        assert!(menu.tick_timeout());
        assert_eq!(menu.remaining(), None);
    }

    #[test]
    fn any_key_cancels_timeout() {
        let config = MenuConfig {
            timeout: 3,
            ..MenuConfig::default()
        };
        let mut menu = MenuState::new(&config, vec![entry("a")]);
        menu.move_down();
        assert_eq!(menu.remaining(), None);
        assert!(!menu.tick_timeout());
    }
}
