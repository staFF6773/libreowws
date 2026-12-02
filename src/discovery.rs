use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use libreowws_core::device_path;
use libreowws_core::entry::{BootAction, BootEntry, EntryOrigin};
use uefi::runtime::{self, VariableVendor};
use uefi::{CString16, cstr16};

use crate::{device, fs};

const LOAD_OPTION_ACTIVE: u32 = 0x0000_0001;

const ESP_CANDIDATES: [(&str, &str); 6] = [
    (
        "Windows Boot Manager",
        "\\EFI\\Microsoft\\Boot\\bootmgfw.efi",
    ),
    ("Linux (GRUB)", "\\EFI\\Linux\\grubx64.efi"),
    ("Ubuntu", "\\EFI\\ubuntu\\grubx64.efi"),
    ("Fedora", "\\EFI\\fedora\\grubx64.efi"),
    ("systemd-boot", "\\EFI\\systemd\\systemd-bootx64.efi"),
    ("Cargador UEFI generico", "\\EFI\\BOOT\\BOOTX64.EFI"),
];

pub fn collect_nvram() -> Vec<BootEntry> {
    let current_path = device::current_device_path();
    let current_file = device::current_file_path();
    let order = boot_order();
    let mut entries = Vec::new();

    for index in order {
        let variable_name = match CString16::try_from(format!("Boot{index:04X}").as_str()) {
            Ok(name) => name,
            Err(_) => continue,
        };
        let Some(data) = read_variable(&variable_name) else {
            continue;
        };
        let Some(entry) = parse_load_option(index, &data) else {
            continue;
        };
        if entry.loader_path().is_none() {
            continue;
        }

        if current_path
            .as_ref()
            .is_some_and(|current| current.as_slice() == entry.loader_path_bytes())
        {
            continue;
        }
        if let (Some(current_file), Some(entry_file)) = (current_file.as_ref(), entry.loader_path())
            && device_path::paths_equal(current_file, &entry_file)
        {
            continue;
        }
        if entry.title.to_ascii_lowercase().contains("libreowws") {
            continue;
        }

        entries.push(entry);
    }

    entries
}

pub fn collect_esp() -> Vec<BootEntry> {
    let current_file = device::current_file_path();
    let mut entries = Vec::new();

    for (title, path) in ESP_CANDIDATES {
        if let Some(current) = current_file.as_ref()
            && device_path::paths_equal(current, path)
        {
            continue;
        }
        if !fs::file_exists(path) {
            continue;
        }

        entries.push(BootEntry {
            id: None,
            title: String::from(title),
            origin: EntryOrigin::Esp,
            action: BootAction::File {
                path: String::from(path),
            },
        });
    }

    entries
}

fn boot_order() -> Vec<u16> {
    if let Some(data) = read_variable(cstr16!("BootOrder")) {
        let mut order = Vec::with_capacity(data.len() / 2);
        for chunk in data.as_chunks::<2>().0 {
            order.push(u16::from_le_bytes(*chunk));
        }
        if !order.is_empty() {
            return order;
        }
    }

    let mut indices = Vec::new();
    for key in runtime::variable_keys().flatten() {
        if key.vendor != VariableVendor::GLOBAL_VARIABLE {
            continue;
        }
        let name = String::from(&key.name);
        if name.len() == 8
            && name
                .get(..4)
                .is_some_and(|prefix| prefix.eq_ignore_ascii_case("Boot"))
            && let Some(hex) = name.get(4..8)
            && let Ok(index) = u16::from_str_radix(hex, 16)
        {
            indices.push(index);
        }
    }
    indices.sort_unstable();
    indices.dedup();
    indices
}

fn read_variable(name: &uefi::CStr16) -> Option<Vec<u8>> {
    let (data, _) = runtime::get_variable_boxed(name, &VariableVendor::GLOBAL_VARIABLE).ok()?;
    Some(data.into_vec())
}

fn parse_load_option(index: u16, data: &[u8]) -> Option<BootEntry> {
    if data.len() < 8 {
        return None;
    }

    let attributes = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
    if attributes & LOAD_OPTION_ACTIVE == 0 {
        return None;
    }

    let file_path_len = u16::from_le_bytes([data[4], data[5]]) as usize;
    if file_path_len == 0 {
        return None;
    }

    let mut offset = 6usize;
    let mut units = Vec::new();
    loop {
        if offset + 2 > data.len() {
            return None;
        }
        let unit = u16::from_le_bytes([data[offset], data[offset + 1]]);
        offset += 2;
        if unit == 0 {
            break;
        }
        units.push(unit);
    }

    let path_start = offset;
    let path_end = path_start.checked_add(file_path_len)?;
    if path_end > data.len() {
        return None;
    }
    let path = &data[path_start..path_end];
    if !device_path::is_valid(path) {
        return None;
    }

    let description = String::from_utf16_lossy(&units);
    let title = if description.trim().is_empty() {
        format!("Entrada UEFI {index:04X}")
    } else {
        description
    };

    Some(BootEntry {
        id: None,
        title,
        origin: EntryOrigin::Nvram,
        action: BootAction::Nvram {
            index,
            device_path: path.to_vec(),
            optional_data: data[path_end..].to_vec(),
        },
    })
}

trait LoaderPathBytes {
    fn loader_path_bytes(&self) -> &[u8];
}

impl LoaderPathBytes for BootEntry {
    fn loader_path_bytes(&self) -> &[u8] {
        match &self.action {
            BootAction::Nvram { device_path, .. } => device_path,
            _ => &[],
        }
    }
}
