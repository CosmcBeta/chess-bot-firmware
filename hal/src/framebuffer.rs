use crate::font::{CELL_W, Font, Glyph};

pub struct FrameBuffer {
    buffer: [u8; 1024],
    width: u8,
    height: u8,
}

impl FrameBuffer {
    pub fn new() -> Self {
        Self {
            buffer: [0; 1024],
            width: 128,
            height: 64,
        }
    }

    pub fn as_bytes(&self) -> &[u8; 1024] {
        &self.buffer
    }

    pub fn clear(&mut self) {
        self.buffer = [0; 1024];
    }

    pub fn set_pixel(&mut self, x: u8, y: u8, on: bool) {
        // checks for bounds
        if x >= self.width || y >= self.height {
            return;
        }

        let bit_position = x as usize + y as usize * self.width as usize;
        let byte = bit_position / 8;
        let bit = bit_position % 8;

        if on {
            self.buffer[byte] |= 1 << bit;
        } else {
            self.buffer[byte] &= !(1 << bit);
        }
    }

    pub fn draw_line(&mut self, x0: u8, y0: u8, x1: u8, y1: u8) {
        let mut x0 = x0 as i16;
        let mut y0 = y0 as i16;
        let x1 = x1 as i16;
        let y1 = y1 as i16;

        let dx = (x1 - x0).abs() as i16;
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs() as i16;
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;

        loop {
            self.set_pixel(x0 as u8, y0 as u8, true);
            let e2 = 2 * err;
            if e2 >= dy {
                if x0 == x1 {
                    break;
                }
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                if y0 == y1 {
                    break;
                }
                err += dx;
                y0 += sy;
            }
        }
    }

    pub fn draw_glyph(&mut self, x: u8, y: u8, glyph: &Glyph) {
        for (gy, row) in glyph.bitmap.iter().enumerate() {
            for gx in 0..glyph.width {
                let mask = 1u8 << (CELL_W - 1 - gx);
                // make the on portion default to true if we want to draw over the background
                self.set_pixel(x + gx, y + gy as u8, row & mask != 0);
            }
        }
    }

    pub fn draw_text(&mut self, x: u8, y: u8, text: &str, font: &Font) {
        let mut cursor_x = x;
        for c in text.chars() {
            if c.is_ascii() {
                let glyph = font.glyphs[c as usize];
                self.draw_glyph(cursor_x, y, &glyph);
                cursor_x += CELL_W;
            }
        }
    }
}
