use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use libreowws_core::config::{self, MAX_CONFIG_BYTES};
use uefi::CString16;
use uefi::boot;
use uefi::proto::media::file::{File, FileAttribute, FileMode, FileType};

use crate::error::{AppError, AppResult};

pub struct LoadedConfig {
    pub config: config::Config,
    pub path: Option<String>,
}

pub fn load_config() -> AppResult<LoadedConfig> {
    const CANDIDATES: [&str; 3] = [
        "\\EFI\\libreowws\\libreowws.cfg",
        "\\EFI\\BOOT\\libreowws.cfg",
        "\\libreowws.cfg",
    ];

    for path in CANDIDATES {
        if !file_exists(path) {
            continue;
        }

        let bytes = read_file(path, MAX_CONFIG_BYTES)?;
        let text = core::str::from_utf8(&bytes)
            .map_err(|_| AppError::new(format!("{path} no es UTF-8 valido")))?;
        let config = config::parse(text)
            .map_err(|error| AppError::new(format!("error en {path}: {error}")))?;

        return Ok(LoadedConfig {
            config,
            path: Some(String::from(path)),
        });
    }

    Ok(LoadedConfig {
        config: config::Config::default(),
        path: None,
    })
}

pub fn file_exists(path: &str) -> bool {
    let Ok(cpath) = CString16::try_from(path) else {
        return false;
    };
    let Ok(mut filesystem) = boot::get_image_file_system(boot::image_handle()) else {
        return false;
    };
    let Ok(mut root) = filesystem.open_volume() else {
        return false;
    };
    root.open(&cpath, FileMode::Read, FileAttribute::empty())
        .is_ok()
}

pub fn read_file(path: &str, max_size: usize) -> AppResult<Vec<u8>> {
    let cpath = CString16::try_from(path)?;
    let mut filesystem = boot::get_image_file_system(boot::image_handle())?;
    let mut root = filesystem.open_volume()?;
    let handle = root.open(&cpath, FileMode::Read, FileAttribute::empty())?;

    let mut file = match handle.into_type()? {
        FileType::Regular(file) => file,
        FileType::Dir(_) => {
            return Err(AppError::new(format!("{path} es un directorio")));
        }
    };

    let mut data = Vec::new();
    let mut chunk = [0u8; 4096];

    loop {
        let read = file.read(&mut chunk)?;
        if read == 0 {
            break;
        }
        if data.len() + read > max_size {
            return Err(AppError::new(format!(
                "{path} supera el limite de {max_size} bytes"
            )));
        }
        data.extend_from_slice(&chunk[..read]);
    }

    Ok(data)
}
