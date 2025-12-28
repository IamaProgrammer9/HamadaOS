// in src/main.rs

#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(hamada_os::test_runner)]
#![reexport_test_harness_main = "test_main"]
#![feature(abi_x86_interrupt)]

use core::panic::PanicInfo;

use hamada_os::vga_buffer::WRITER;

mod serial;
mod vga_buffer;
mod colors;

#[no_mangle]
pub extern "C" fn _start() -> ! {
    println!("I like bananas!");
    let pos = WRITER.lock().row_position;
    println!("Current row: {}", pos);

    #[cfg(test)]
    test_main();

    hamada_os::init();
    hamada_os::hlt_loop();
}

/// This function is called on panic.
#[cfg(not(test))]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    hamada_os::hlt_loop();
    loop {}
}

#[cfg(test)]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    hamada_os::test_panic_handler(info)
}