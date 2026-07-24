use core::mem;

use hal::{board::Board, framebuffer::FrameBuffer, input::InputDevice};

use crate::graphics::screen::Screen;

pub struct App {
    pub framebuffer: FrameBuffer,
    screen: Screen,
}

impl App {
    pub fn new() -> Self {
        Self {
            framebuffer: FrameBuffer::new(),
            screen: Screen::Splash,
        }
    }

    pub fn update<B: Board>(&mut self, board: &mut B) {
        while let Some(event) = board.input().poll() {
            let current = mem::replace(&mut self.screen, Screen::Splash);
            self.screen = current.handle_event(event);
        }
    }

    pub fn draw<B: Board>(&mut self, board: &mut B) {
        self.framebuffer.clear();
        self.screen.draw(&mut self.framebuffer);
    }
}
