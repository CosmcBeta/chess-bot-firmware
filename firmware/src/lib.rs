#![no_std]

pub mod app;
pub mod graphics;

use hal::{board::Board, display::Display};

use crate::app::App;

pub fn run<B: Board>(mut board: B) {
    let mut app = App::new();
    loop {
        app.update(&mut board);
        app.draw(&mut board);
        board.display().flush(app.framebuffer.as_bytes());
    }
}
