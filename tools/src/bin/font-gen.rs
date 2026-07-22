use std::{cmp::max, error::Error, fs::File, io::Write};

use clap::Parser;
use image::{ImageError, ImageReader, Pixel, RgbaImage};

const CELL_W: u32 = 6;
const CELL_H: u32 = 8;
const COLS: u32 = 16;
const ROWS: u32 = 8;

const LAYOUT: [CellDef; 128] = [
    CellDef::Ascii('A'),
    CellDef::Ascii('B'),
    CellDef::Ascii('C'),
    CellDef::Ascii('D'),
    CellDef::Ascii('E'),
    CellDef::Ascii('F'),
    CellDef::Ascii('G'),
    CellDef::Ascii('H'),
    CellDef::Ascii('I'),
    CellDef::Ascii('J'),
    CellDef::Ascii('K'),
    CellDef::Ascii('L'),
    CellDef::Ascii('M'),
    CellDef::Ascii('N'),
    CellDef::Ascii('O'),
    CellDef::Ascii('P'),
    CellDef::Ascii('Q'),
    CellDef::Ascii('R'),
    CellDef::Ascii('S'),
    CellDef::Ascii('T'),
    CellDef::Ascii('U'),
    CellDef::Ascii('V'),
    CellDef::Ascii('W'),
    CellDef::Ascii('X'),
    CellDef::Ascii('Y'),
    CellDef::Ascii('Z'),
    CellDef::Ascii('a'),
    CellDef::Ascii('b'),
    CellDef::Ascii('c'),
    CellDef::Ascii('d'),
    CellDef::Ascii('e'),
    CellDef::Ascii('f'),
    CellDef::Ascii('g'),
    CellDef::Ascii('h'),
    CellDef::Ascii('i'),
    CellDef::Ascii('j'),
    CellDef::Ascii('k'),
    CellDef::Ascii('l'),
    CellDef::Ascii('m'),
    CellDef::Ascii('n'),
    CellDef::Ascii('o'),
    CellDef::Ascii('p'),
    CellDef::Ascii('q'),
    CellDef::Ascii('r'),
    CellDef::Ascii('s'),
    CellDef::Ascii('t'),
    CellDef::Ascii('u'),
    CellDef::Ascii('v'),
    CellDef::Ascii('w'),
    CellDef::Ascii('x'),
    CellDef::Ascii('y'),
    CellDef::Ascii('z'),
    CellDef::Ascii('0'),
    CellDef::Ascii('1'),
    CellDef::Ascii('2'),
    CellDef::Ascii('3'),
    CellDef::Ascii('4'),
    CellDef::Ascii('5'),
    CellDef::Ascii('6'),
    CellDef::Ascii('7'),
    CellDef::Ascii('8'),
    CellDef::Ascii('9'),
    CellDef::Ascii('!'),
    CellDef::Ascii('?'),
    CellDef::Ascii('.'),
    CellDef::Ascii(','),
    CellDef::Ascii('"'),
    CellDef::Ascii('\''),
    CellDef::Ascii('#'),
    CellDef::Ascii('$'),
    CellDef::Ascii('%'),
    CellDef::Ascii('&'),
    CellDef::Ascii('('),
    CellDef::Ascii(')'),
    CellDef::Ascii('*'),
    CellDef::Ascii('+'),
    CellDef::Ascii('-'),
    CellDef::Ascii('/'),
    CellDef::Ascii(':'),
    CellDef::Ascii(';'),
    CellDef::Ascii('<'),
    CellDef::Ascii('>'),
    CellDef::Ascii('='),
    CellDef::Ascii('@'),
    CellDef::Ascii('['),
    CellDef::Ascii(']'),
    CellDef::Ascii('\\'),
    CellDef::Ascii('^'),
    CellDef::Ascii('_'),
    CellDef::Ascii('`'),
    CellDef::Ascii('{'),
    CellDef::Ascii('}'),
    CellDef::Ascii('|'),
    CellDef::Ascii('~'),
    CellDef::Symbol(Symbol::RightArrow),
    CellDef::Symbol(Symbol::LeftArrow),
    CellDef::Symbol(Symbol::UpArrow),
    CellDef::Symbol(Symbol::DownArrow),
    CellDef::Symbol(Symbol::RightTriangle),
    CellDef::Symbol(Symbol::LeftTriangle),
    CellDef::Symbol(Symbol::ChessRook),
    CellDef::Empty,
    CellDef::Empty,
    CellDef::Empty,
    CellDef::Empty,
    CellDef::Empty,
    CellDef::Empty,
    CellDef::Empty,
    CellDef::Empty,
    CellDef::Empty,
    CellDef::Empty,
    CellDef::Empty,
    CellDef::Empty,
    CellDef::Empty,
    CellDef::Empty,
    CellDef::Empty,
    CellDef::Empty,
    CellDef::Empty,
    CellDef::Empty,
    CellDef::Empty,
    CellDef::Empty,
    CellDef::Empty,
    CellDef::Empty,
    CellDef::Empty,
    CellDef::Empty,
    CellDef::Empty,
    CellDef::Empty,
    CellDef::Empty,
];

/// Generates a rust file containing the bitmap for a font from a png
#[derive(Parser, Debug)]
#[command(about)]
struct Args {
    /// File path for the png of the font
    #[arg(short, long, default_value_t = "assets/fonts/default-text.png".to_string())]
    input: String,

    /// Directory of the outputted file
    #[arg(short, long, default_value_t = "firmware/src/graphics/fonts/default-font.rs".to_string())]
    output: String,
}

#[derive(Copy, Clone)]
struct Glyph {
    width: u8,
    bitmap: [u8; 8],
}

enum CellDef {
    Ascii(char),
    Symbol(Symbol),
    Empty,
}

#[derive(Copy, Clone)]
enum Symbol {
    RightArrow,
    LeftArrow,
    UpArrow,
    DownArrow,
    RightTriangle,
    LeftTriangle,
    ChessRook,
}

// Assigns ascii value from list of non displayed ascii characters
impl Symbol {
    fn index(self) -> u8 {
        match self {
            Self::RightArrow => 0,
            Self::LeftArrow => 1,
            Self::UpArrow => 2,
            Self::DownArrow => 3,
            Self::RightTriangle => 4,
            Self::LeftTriangle => 5,
            Self::ChessRook => 6,
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();

    let image = load_image(&args.input)?;

    let glyphs = create_glyphs(&image)?.map(|glyph| match glyph {
        Some(g) => g,
        None => {
            let bitmap = [0u8; 8];
            Glyph { width: 0, bitmap }
        }
    });

    create_file(&glyphs, &args.output)?;

    Ok(())
}

fn load_image(path: &str) -> Result<RgbaImage, ImageError> {
    Ok(ImageReader::open(path)?.decode()?.to_rgba8())
}

fn create_glyphs(img: &RgbaImage) -> Result<[Option<Glyph>; 128], ImageError> {
    let mut glyphs: [Option<Glyph>; 128] = [None; 128];

    for row in 0..ROWS {
        for col in 0..COLS {
            let glyph_index = row * COLS + col;
            let base_x = col * CELL_W;
            let base_y = row * CELL_H;

            let mut bitmap = [0u8; 8];
            let mut max_lit_col = 0;

            for py in 0..CELL_H {
                for px in 0..CELL_W {
                    let pixel = img.get_pixel(base_x + px, base_y + py);
                    if pixel.alpha() != 0 {
                        bitmap[py as usize] |= 1 << (CELL_W - 1 - px);
                        max_lit_col = max(max_lit_col, px + 1);
                    }
                }
            }

            let width: u8 = if max_lit_col == 0 {
                CELL_W as u8
            } else {
                max_lit_col as u8
            };

            match LAYOUT[glyph_index as usize] {
                CellDef::Ascii(c) => {
                    glyphs[c as usize] = Some(Glyph { width, bitmap });
                }
                CellDef::Symbol(symbol) => {
                    glyphs[symbol.index() as usize] = Some(Glyph { width, bitmap })
                }
                CellDef::Empty => {}
            }
        }
    }

    Ok(glyphs)
}

fn create_file(glyphs: &[Glyph; 128], output_path: &str) -> Result<(), std::io::Error> {
    let mut file = File::create(output_path)?;
    file.write_all(
        b"// ----------------------------------------------------
// This file was automatically generated.
//
// Do not edit manually.
//
// Generated by tools/fontgen.
// ----------------------------------------------------\n\n",
    )?;
    file.write_all(b"const FONT: [Glyph; 128] = [\n")?;
    for (index, glyph) in glyphs.iter().enumerate() {
        let ascii_string = format!("\t// ASCII {index}\n");
        file.write_all(ascii_string.as_bytes())?;
        file.write_all(b"\tGlyph {\n")?;

        let width_string = format!("\t\twidth: {},\n", glyph.width);
        file.write_all(width_string.as_bytes())?;
        file.write_all(b"\t\tbitmap: [\n")?;

        for byte in glyph.bitmap {
            let byte_string = format!("\t\t\t{:#010b},\n", byte);
            file.write_all(byte_string.as_bytes())?;
        }

        file.write_all(b"\t\t],\n\t},\n")?;
    }

    file.write_all(b"];")?;

    Ok(())
}
