use hal::{framebuffer::FrameBuffer, input::InputEvent};

use crate::graphics::screen::Screen;

pub struct State {
    pub selected: u8,
}

pub fn draw(state: &State, framebuffer: &mut FrameBuffer) {
    todo!()
}

pub fn handle_event(state: State, event: InputEvent) -> Screen {
    todo!()
}
