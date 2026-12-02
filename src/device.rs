use alloc::string::String;
use alloc::vec::Vec;

use uefi::CString16;
use uefi::boot;
use uefi::proto::device_path::build::{DevicePathBuilder, media::FilePath};
use uefi::proto::device_path::{
    DevicePath, DeviceSubType, DeviceType, LoadedImageDevicePath, media,
};
use uefi::proto::loaded_image::LoadedImage;

use crate::error::{AppError, AppResult};

pub fn current_device_path() -> Option<Vec<u8>> {
    let handle = boot::image_handle();
    let protocol = boot::open_protocol_exclusive::<LoadedImageDevicePath>(handle).ok()?;
    Some(protocol.as_bytes().to_vec())
}

pub fn current_file_path() -> Option<String> {
    let handle = boot::image_handle();
    let protocol = boot::open_protocol_exclusive::<LoadedImage>(handle).ok()?;
    let file_path = protocol.file_path()?;

    for node in file_path.node_iter() {
        if node.device_type() == DeviceType::MEDIA
            && node.sub_type() == DeviceSubType::MEDIA_FILE_PATH
            && let Ok(path) = <&media::FilePath>::try_from(node)
            && let Ok(cstring) = path.path_name().to_cstring16()
        {
            let string: String = (&cstring).into();
            return Some(string);
        }
    }

    None
}

pub fn build_for_file(path: &str) -> AppResult<Vec<u8>> {
    let full = current_device_path()
        .ok_or_else(|| AppError::new("no se pudo obtener el device path de libreowws"))?;
    let current = <&DevicePath>::try_from(full.as_slice())?;
    let cpath = CString16::try_from(path)?;

    let mut buffer = Vec::new();
    let mut builder = DevicePathBuilder::with_vec(&mut buffer);
    for node in current.node_iter() {
        if node.device_type() == DeviceType::END {
            break;
        }
        if node.device_type() == DeviceType::MEDIA
            && node.sub_type() == DeviceSubType::MEDIA_FILE_PATH
        {
            continue;
        }
        builder = builder.push(&node)?;
    }
    builder = builder.push(&FilePath { path_name: &cpath })?;
    let device_path = builder.finalize()?;

    Ok(device_path.as_bytes().to_vec())
}

pub fn device_path_from_raw(bytes: &[u8]) -> AppResult<&DevicePath> {
    <&DevicePath>::try_from(bytes).map_err(AppError::from)
}
