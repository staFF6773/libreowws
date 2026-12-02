use alloc::string::String;
use core::fmt;

#[derive(Debug)]
pub struct AppError {
    message: String,
}

impl AppError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl From<uefi::Error> for AppError {
    fn from(error: uefi::Error) -> Self {
        Self::new(alloc::format!("{error:?}"))
    }
}

impl From<uefi::proto::device_path::build::BuildError> for AppError {
    fn from(error: uefi::proto::device_path::build::BuildError) -> Self {
        Self::new(alloc::format!("device path: {error:?}"))
    }
}

impl From<uefi::proto::device_path::ByteConversionError> for AppError {
    fn from(error: uefi::proto::device_path::ByteConversionError) -> Self {
        Self::new(alloc::format!("device path: {error:?}"))
    }
}

impl From<uefi::data_types::FromSliceWithNulError> for AppError {
    fn from(error: uefi::data_types::FromSliceWithNulError) -> Self {
        Self::new(alloc::format!("cadena UEFI: {error:?}"))
    }
}

impl From<uefi::data_types::FromStrError> for AppError {
    fn from(error: uefi::data_types::FromStrError) -> Self {
        Self::new(alloc::format!("cadena UEFI: {error:?}"))
    }
}

pub type AppResult<T> = Result<T, AppError>;
