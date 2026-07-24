use std::time::Instant;

use hal::clock::Clock;

pub struct SimClock {
    start: Instant,
}

impl SimClock {
    pub fn new() -> Self {
        Self {
            start: Instant::now(),
        }
    }
}

impl Clock for SimClock {
    fn millis(&self) -> u32 {
        self.start.elapsed().as_millis() as u32
    }
}
