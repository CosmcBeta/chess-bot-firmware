use hal::board::Board;

use crate::{clock::SimClock, display::SimDisplay, input::SimInput};

pub struct SimBoard {
    display: SimDisplay,
    input: SimInput,
    clock: SimClock,
}

impl SimBoard {
    pub fn new() -> Self {
        Self {
            display: SimDisplay::new(),
            input: SimInput::new(),
            clock: SimClock::new(),
        }
    }

    pub fn input_mut(&mut self) -> &mut SimInput {
        &mut self.input
    }

    pub fn display_ref(&self) -> &SimDisplay {
        &self.display
    }

    pub fn display_rgba(&self) -> &[u8] {
        self.display.display_rgba()
    }
}

impl Board for SimBoard {
    type Display = SimDisplay;
    type Input = SimInput;
    type Clock = SimClock;

    fn display(&mut self) -> &mut Self::Display {
        &mut self.display
    }

    fn input(&mut self) -> &mut Self::Input {
        &mut self.input
    }

    fn clock(&self) -> &Self::Clock {
        &self.clock
    }
}
