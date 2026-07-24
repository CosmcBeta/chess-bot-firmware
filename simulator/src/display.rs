use hal::display::Display;

use crate::config::{HEIGHT, WIDTH};

pub struct SimDisplay {
    rgba: Vec<u8>,
}

impl SimDisplay {
    pub fn new() -> Self {
        Self {
            rgba: vec![0; (WIDTH * HEIGHT * 4) as usize],
        }
    }

    pub fn display_rgba(&self) -> &[u8] {
        &self.rgba
    }
}

impl Display for SimDisplay {
    fn flush(&mut self, buffer: &[u8; 1024]) {
        let width = WIDTH as usize;

        for page in 0..8 {
            for x in 0..width {
                let byte = buffer[page * width + x];
                for bit in 0..8 {
                    let y = page * 8 + bit;
                    let on = (byte >> bit) & 1 != 0;

                    let rgba_index = (y * width + x) * 4;
                    let color = if on { 0xFF } else { 0x00 }; // white on / black off
                    self.rgba[rgba_index] = color; // R
                    self.rgba[rgba_index + 1] = color; // G
                    self.rgba[rgba_index + 2] = color; // B
                    self.rgba[rgba_index + 3] = 0xFF; // A, always opaque
                }
            }
        }
    }
}
