use std::collections::VecDeque;

use hal::input::{InputDevice, InputEvent};

pub struct SimInput {
    queue: VecDeque<InputEvent>,
}

impl SimInput {
    pub fn new() -> Self {
        Self {
            queue: VecDeque::new(),
        }
    }

    pub fn push(&mut self, event: InputEvent) {
        self.queue.push_back(event);
    }
}

impl InputDevice for SimInput {
    fn poll(&mut self) -> Option<hal::input::InputEvent> {
        self.queue.pop_front()
    }
}
