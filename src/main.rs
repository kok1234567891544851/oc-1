#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]

use core::panic::PanicInfo;
use x86_64::instructions::hlt;

/// Entry point from bootloader
#[no_mangle]
pub extern "C" fn _start() -> ! {
    println!("Hello from RustOS!");
    
    // Infinite loop to prevent CPU from running random memory
    loop {
        hlt();
    }
}

/// Panic handler
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    loop {
        hlt();
    }
}
