use alloc::string::String;
use core::fmt::{self, Write};
use core::time::Duration;

use libreowws_core::MenuState;
use libreowws_core::entry::BootEntry;
use uefi::boot;
use uefi::proto::console::text::{Color, Key, ScanCode};
use uefi::system;

const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn clear() {
    system::with_stdout(|stdout| {
        let _ = stdout.clear();
        let _ = stdout.set_cursor_position(0, 0);
    });
}

pub fn set_color(foreground: Color, background: Color) {
    system::with_stdout(|stdout| {
        let _ = stdout.set_color(foreground, background);
    });
}

pub fn reset_color() {
    set_color(Color::LightGray, Color::Black);
}

pub fn write_str(text: &str) {
    system::with_stdout(|stdout| {
        let _ = stdout.write_str(text);
    });
}

pub fn write_fmt(args: fmt::Arguments<'_>) {
    system::with_stdout(|stdout| {
        let _ = stdout.write_fmt(args);
    });
}

pub fn draw_menu(menu: &MenuState) {
    clear();
    reset_color();

    set_color(Color::Cyan, Color::Black);
    write_fmt(format_args!("libreowws {VERSION}"));
    set_color(Color::DarkGray, Color::Black);
    write_str("  |  gestor de arranque UEFI\n");
    set_color(Color::Blue, Color::Black);
    write_str("--------------------------------------------------------------\n\n");

    set_color(Color::White, Color::Black);
    write_str(menu.title());
    write_str("\n\n");

    for (index, entry) in menu.entries().iter().enumerate() {
        let selected = index == menu.selected_index();
        if selected {
            set_color(Color::Black, Color::LightGray);
        } else {
            set_color(Color::LightGray, Color::Black);
        }

        let marker = if selected { " > " } else { "   " };
        let title = truncate(&entry.title, 62);
        write_fmt(format_args!(
            "{marker}{:>2}. [{}] {:<62}\n",
            index + 1,
            entry.origin.label(),
            title
        ));
    }

    reset_color();
    write_str("\n");
    set_color(Color::DarkGray, Color::Black);
    write_str("--------------------------------------------------------------\n");

    if let Some(remaining) = menu.remaining() {
        set_color(Color::Yellow, Color::Black);
        write_fmt(format_args!(
            "Arranque automatico en {remaining}s. Pulsa una tecla para cancelar.\n"
        ));
    } else {
        set_color(Color::DarkGray, Color::Black);
        write_str("Selecciona con las flechas y pulsa Enter.\n");
    }

    set_color(Color::DarkGray, Color::Black);
    write_str("Esc/q: salir al firmware   r: reiniciar\n");
    reset_color();
}

pub fn show_booting(entry: &BootEntry) {
    clear();
    reset_color();
    set_color(Color::LightCyan, Color::Black);
    write_str("libreowws\n\n");
    set_color(Color::White, Color::Black);
    write_fmt(format_args!("Arrancando: {}\n\n", entry.title));
    set_color(Color::DarkGray, Color::Black);
    write_str("Cargando imagen UEFI...\n");
    reset_color();
}

pub fn show_returned(entry: &BootEntry) {
    clear();
    reset_color();
    set_color(Color::Yellow, Color::Black);
    write_str("libreowws\n\n");
    set_color(Color::White, Color::Black);
    write_fmt(format_args!(
        "La imagen \"{}\" termino y devolvio el control.\n\n",
        entry.title
    ));
    set_color(Color::DarkGray, Color::Black);
    write_str("Pulsa una tecla para volver al menu.\n");
    reset_color();
    wait_for_key_forever();
}

pub fn show_error(message: &str) {
    clear();
    reset_color();
    set_color(Color::LightRed, Color::Black);
    write_str("libreowws - error\n\n");
    set_color(Color::White, Color::Black);
    write_str(message);
    write_str("\n\n");
    set_color(Color::DarkGray, Color::Black);
    write_str("Pulsa una tecla para continuar.\n");
    reset_color();
    wait_for_key_forever();
}

pub fn read_key() -> Option<Key> {
    system::with_stdin(|stdin| stdin.read_key().ok().flatten())
}

pub fn wait_for_key(timeout: Duration) -> Option<Key> {
    let mut remaining_ms = timeout.as_millis().min(u128::from(u64::MAX)) as u64;

    loop {
        if let Some(key) = read_key() {
            return Some(key);
        }
        if remaining_ms == 0 {
            return None;
        }
        let step = remaining_ms.min(50);
        boot::stall(Duration::from_millis(step));
        remaining_ms -= step;
    }
}

pub fn wait_for_key_forever() {
    loop {
        if read_key().is_some() {
            return;
        }
        boot::stall(Duration::from_millis(50));
    }
}

pub fn printable_char(key: Key) -> Option<char> {
    match key {
        Key::Printable(value) => Some(char::from(value)),
        Key::Special(_) => None,
    }
}

pub fn is_up(key: Key) -> bool {
    matches!(key, Key::Special(ScanCode::UP))
}

pub fn is_down(key: Key) -> bool {
    matches!(key, Key::Special(ScanCode::DOWN))
}

pub fn is_escape(key: Key) -> bool {
    matches!(key, Key::Special(ScanCode::ESCAPE))
}

fn truncate(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return String::from(text);
    }

    let mut result: String = text.chars().take(max_chars.saturating_sub(3)).collect();
    result.push_str("...");
    result
}
