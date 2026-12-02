#![no_std]
#![no_main]

use core::time::Duration;

use uefi::boot;
use uefi::prelude::*;

#[entry]
fn main() -> Status {
    if uefi::helpers::init().is_err() {
        return Status::ABORTED;
    }

    uefi::println!();
    uefi::println!("==============================================");
    uefi::println!("LIBREOWWS TEST PAYLOAD OK");
    uefi::println!("==============================================");
    uefi::println!();
    boot::stall(Duration::from_secs(2));

    Status::SUCCESS
}
