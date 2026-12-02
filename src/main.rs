#![no_std]
#![no_main]

extern crate alloc;

mod boot;
mod device;
mod discovery;
mod error;
mod fs;
mod ui;

use alloc::format;
use core::time::Duration;

use libreowws_core::MenuState;
use libreowws_core::entry::BootEntry;
use uefi::prelude::*;
use uefi::proto::console::text::Key;
use uefi::runtime::{self, ResetType};

use crate::error::{AppError, AppResult};

#[entry]
fn main() -> Status {
    if let Err(error) = uefi::helpers::init() {
        ui::show_error(&format!("No se pudo inicializar libreowws: {error:?}"));
        return Status::ABORTED;
    }

    match run() {
        Ok(()) => Status::SUCCESS,
        Err(error) => {
            ui::show_error(error.message());
            Status::ABORTED
        }
    }
}

fn run() -> AppResult<()> {
    let mut loaded = fs::load_config()?;
    if loaded.path.is_none() {
        loaded.config.menu.title = alloc::string::String::from("libreowws (modo automatico)");
    }

    let nvram = discovery::collect_nvram();
    let esp = discovery::collect_esp();
    let entries = libreowws_core::discover::build_entries(&loaded.config, nvram, esp);

    if entries.is_empty() {
        return Err(AppError::new(
            "No se encontro ninguna entrada de arranque.\n\
             Revisa la configuracion o las entradas UEFI del firmware.",
        ));
    }

    let mut menu = MenuState::new(&loaded.config.menu, entries);

    loop {
        ui::draw_menu(&menu);

        match ui::wait_for_key(Duration::from_secs(1)) {
            Some(key) => {
                if handle_key(&mut menu, key)? {
                    return Ok(());
                }
            }
            None => {
                if menu.tick_timeout()
                    && let Some(entry) = menu.selected_entry().cloned()
                {
                    launch(&entry);
                }
            }
        }
    }
}

fn handle_key(menu: &mut MenuState, key: Key) -> AppResult<bool> {
    if ui::is_up(key) {
        menu.move_up();
        return Ok(false);
    }
    if ui::is_down(key) {
        menu.move_down();
        return Ok(false);
    }
    if ui::is_escape(key) {
        return Ok(true);
    }

    let Some(character) = ui::printable_char(key) else {
        menu.cancel_timeout();
        return Ok(false);
    };

    match character {
        '\r' | '\n' => {
            menu.cancel_timeout();
            if let Some(entry) = menu.selected_entry().cloned() {
                launch(&entry);
            }
        }
        'q' | 'Q' => return Ok(true),
        'r' | 'R' => runtime::reset(ResetType::COLD, Status::SUCCESS, None),
        '1'..='9' => {
            let index = usize::from(character as u8 - b'1');
            if index < menu.entries().len() {
                menu.select(index);
                if let Some(entry) = menu.selected_entry().cloned() {
                    launch(&entry);
                }
            }
        }
        _ => menu.cancel_timeout(),
    }

    Ok(false)
}

fn launch(entry: &BootEntry) {
    ui::show_booting(entry);
    match boot::boot_entry(entry) {
        Ok(()) => ui::show_returned(entry),
        Err(error) => ui::show_error(&format!(
            "No se pudo arrancar \"{}\".\n\n{}",
            entry.title, error
        )),
    }
}
