use winit::event_loop::EventLoop;

use crate::simulator::Simulator;

mod board;
mod clock;
mod config;
mod display;
mod input;
mod simulator;

fn main() {
    let event_loop = EventLoop::new().unwrap();
    let mut sim = Simulator::new();
    event_loop.run_app(&mut sim).unwrap();
}
