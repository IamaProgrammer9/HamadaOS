use crate::colors;
use core::fmt;

const VGA_BUFFER: *mut u8 = 0xb8000 as *mut u8;
const BUFFER_HEIGHT: usize = 25;
const BUFFER_WIDTH: usize = 80;

// Keep your existing functions
pub fn write_char(character: u8, color: u8, position: usize) {
    unsafe {
        let offset = position * 2;
        *VGA_BUFFER.add(offset) = character;
        *VGA_BUFFER.add(offset + 1) = color;
    }
}

pub fn write_string(text: &str, color: u8, row: usize, col: usize) {
    let position = row * 80 + col;
    for (i, byte) in text.bytes().enumerate() {
        write_char(byte, color, position + i);
    }
}

pub fn clear_screen(color: u8) {
    for i in 0..(80 * 25) {
        write_char(b' ', color, i);
    }
}

// NEW: Add a Writer struct for println
static mut WRITER: Writer = Writer {
    column_position: 0,
    row_position: 0,
    color_code: 0x0F, // White on black
};

pub struct Writer {
    column_position: usize,
    row_position: usize,
    color_code: u8,
}

impl Writer {
    pub fn write_byte(&mut self, byte: u8) {
        match byte {
            b'\n' => self.new_line(),
            byte => {
                if self.column_position >= BUFFER_WIDTH {
                    self.new_line();
                }

                let position = self.row_position * BUFFER_WIDTH + self.column_position;
                write_char(byte, self.color_code, position);
                self.column_position += 1;
            }
        }
    }

    pub fn write_string(&mut self, s: &str) {
        for byte in s.bytes() {
            match byte {
                0x20..=0x7e | b'\n' => self.write_byte(byte),
                _ => self.write_byte(0xfe), // █ for unprintable chars
            }
        }
    }

    fn new_line(&mut self) {
        self.column_position = 0;
        if self.row_position < BUFFER_HEIGHT - 1 {
            self.row_position += 1;
        } else {
            self.scroll();
        }
    }

    fn scroll(&mut self) {
        // Move all lines up by one
        for row in 1..BUFFER_HEIGHT {
            for col in 0..BUFFER_WIDTH {
                let position = row * BUFFER_WIDTH + col;
                let prev_position = (row - 1) * BUFFER_WIDTH + col;
                unsafe {
                    let src_offset = position * 2;
                    let dst_offset = prev_position * 2;
                    *VGA_BUFFER.add(dst_offset) = *VGA_BUFFER.add(src_offset);
                    *VGA_BUFFER.add(dst_offset + 1) = *VGA_BUFFER.add(src_offset + 1);
                }
            }
        }
        // Clear the last row
        for col in 0..BUFFER_WIDTH {
            let position = (BUFFER_HEIGHT - 1) * BUFFER_WIDTH + col;
            write_char(b' ', self.color_code, position);
        }
    }
}

impl fmt::Write for Writer {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.write_string(s);
        Ok(())
    }
}

// Public print function
pub fn _print(args: fmt::Arguments) {
    use core::fmt::Write;
    unsafe {
        WRITER.write_fmt(args).unwrap();
    }
}

// Macros for easy printing
#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => ($crate::vga_buffer::_print(format_args!($($arg)*)));
}

#[macro_export]
macro_rules! println {
    () => ($crate::print!("\n"));
    ($($arg:tt)*) => ($crate::print!("{}\n", format_args!($($arg)*)));
}