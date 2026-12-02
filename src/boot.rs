use alloc::string::String;
use alloc::vec::Vec;

use libreowws_core::entry::{BootAction, BootEntry};
use uefi::boot::{self, LoadImageSource};
use uefi::proto::BootPolicy;
use uefi::proto::loaded_image::LoadedImage;

use crate::device;
use crate::error::{AppError, AppResult};

pub fn boot_entry(entry: &BootEntry) -> AppResult<()> {
    match &entry.action {
        BootAction::File { path } => {
            let device_path = device::build_for_file(path)?;
            load_and_start(&device_path, None)
        }
        BootAction::Nvram {
            device_path,
            optional_data,
            ..
        } => {
            let options = if optional_data.is_empty() {
                None
            } else {
                Some(optional_data.as_slice())
            };
            load_and_start(device_path, options)
        }
        BootAction::Linux {
            kernel,
            initrd,
            cmdline,
        } => {
            let device_path = device::build_for_file(kernel)?;
            let options = linux_load_options(cmdline, initrd.as_deref());
            load_and_start(&device_path, Some(&options))
        }
        BootAction::NvramName { name } => Err(AppError::new(alloc::format!(
            "la entrada NVRAM \"{name}\" no fue resuelta"
        ))),
        BootAction::Unavailable { reason } => Err(AppError::new(reason.clone())),
    }
}

fn load_and_start(device_path_bytes: &[u8], options: Option<&[u8]>) -> AppResult<()> {
    let device_path = device::device_path_from_raw(device_path_bytes)?;
    let image_handle = boot::load_image(
        boot::image_handle(),
        LoadImageSource::FromDevicePath {
            device_path,
            boot_policy: BootPolicy::BootSelection,
        },
    )?;

    if let Some(options) = options {
        let mut loaded = boot::open_protocol_exclusive::<LoadedImage>(image_handle)?;
        // SAFETY: `options` lives until `start_image` returns and is not mutated.
        unsafe {
            loaded.set_load_options(options.as_ptr(), options.len() as u32);
        }
    }

    let result = boot::start_image(image_handle);
    let _ = boot::unload_image(image_handle);
    result.map_err(AppError::from)
}

fn linux_load_options(cmdline: &str, initrd: Option<&str>) -> Vec<u8> {
    let mut line = String::from(cmdline);

    if let Some(initrd) = initrd
        && !has_initrd_option(&line)
    {
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str("initrd=");
        line.push_str(initrd);
    }

    let mut bytes = Vec::with_capacity((line.encode_utf16().count() + 1) * 2);
    for unit in line.encode_utf16().chain(core::iter::once(0)) {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    bytes
}

fn has_initrd_option(cmdline: &str) -> bool {
    cmdline
        .split_whitespace()
        .any(|part| part.starts_with("initrd="))
}
