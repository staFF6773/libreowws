#![cfg_attr(not(test), no_std)]
#![deny(unsafe_code)]

extern crate alloc;

pub mod config;
pub mod device_path;
pub mod discover;
pub mod entry;
pub mod menu;

pub use config::{Config, ConfigError, EntryConfig, MenuConfig};
pub use entry::{BootAction, BootEntry, EntryOrigin};
pub use menu::MenuState;
