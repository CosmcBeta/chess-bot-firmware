pub struct Font {
    pub height: u8,
    pub glyphs: [Glyph; 128],
}

pub struct Glyph {
    pub width: u8,
    pub bitmap: [u8; 8],
}
