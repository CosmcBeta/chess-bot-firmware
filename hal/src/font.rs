pub const CELL_W: u8 = 6;
pub const CELL_H: u8 = 8;

pub struct Font {
    pub height: u8,
    pub glyphs: [Glyph; 128],
}

#[derive(Copy, Clone)]
pub struct Glyph {
    pub width: u8,
    pub bitmap: [u8; 8],
}
