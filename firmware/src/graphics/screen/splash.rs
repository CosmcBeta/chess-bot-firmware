use hal::{framebuffer::FrameBuffer, input::InputEvent};

use crate::graphics::{fonts::default::DEFAULT, screen::Screen};

pub fn draw(framebuffer: &mut FrameBuffer) {
    framebuffer.draw_text(30, 30, "Test Number 1", &DEFAULT);
}

pub fn handle_event(event: InputEvent) -> Screen {
    todo!()
}
