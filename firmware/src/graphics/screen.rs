use hal::{framebuffer::FrameBuffer, input::InputEvent};

mod main_menu;
mod splash;

pub enum Screen {
    MainMenu(main_menu::State),
    Splash,
}

impl Screen {
    pub fn draw(&self, framebuffer: &mut FrameBuffer) {
        match self {
            Self::MainMenu(state) => main_menu::draw(state, framebuffer),
            Self::Splash => splash::draw(framebuffer),
        }
    }

    pub fn handle_event(self, event: InputEvent) -> Screen{
        // each function would be a match or something to handle the input, then return the updated screen
        match self {
            Self::MainMenu(state) => main_menu::handle_event(state, event),
            Self::Splash => splash::handle_event(event)
        }
    }
}
