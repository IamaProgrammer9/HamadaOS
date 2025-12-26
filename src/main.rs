#![no_std]
#![no_main]

#![feature(custom_test_frameworks)]
#![test_runner(crate::test_runner)]
#![reexport_test_harness_main = "test_main"]  // ← ADD THIS!

use core::panic::PanicInfo;

mod colors;
mod vga_buffer;
mod serial;

#[cfg(test)]
pub fn test_runner(tests: &[&dyn Testable]) { // new
    serial_println!("Running {} tests", tests.len());
    for test in tests {
        test.run(); // new
    }
    exit_qemu(QemuExitCode::Success);
}

#[test_case]
fn trivial_assertion() {
    serial_print!("trivial assertion... ");
    assert_eq!(1, 1);
    serial_println!("[ok]");
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    loop {}
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    // Clear screen first
    vga_buffer::clear_screen(colors::color_code(colors::WHITE, colors::BLACK));
    
    // In test mode, run tests
    #[cfg(test)]
    test_main();  // ← ADD THIS!
    
    // In normal mode, show welcome message
    #[cfg(not(test))]
    {
        vga_buffer::write_string(
            "Welcome to Hamada OS!", 
            colors::color_code(colors::RED, colors::BLACK),
            0,
            0
        );
        vga_buffer::write_string(
            "We wish you have a fun time :)",
            colors::color_code(colors::GREEN, colors::BLACK),
            1,
            0
        );
    }

    loop {}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum QemuExitCode {
    Success = 0x10,
    Failed = 0x11,
}

pub fn exit_qemu(exit_code: QemuExitCode) {
    use x86_64::instructions::port::Port;

    unsafe {
        let mut port = Port::new(0xf4);
        port.write(exit_code as u32);
    }
}

pub trait Testable {
    fn run(&self) -> ();
}

impl<T> Testable for T
where
    T: Fn(),
{
    fn run(&self) {
        serial_print!("{}...\t", core::any::type_name::<T>());
        self();
        serial_println!("[ok]");
    }
}
