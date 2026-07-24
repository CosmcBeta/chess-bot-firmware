use crate::{clock::Clock, display::Display, input::InputDevice};

// add input, clocks, other sensors as types just like display
pub trait Board {
    type Display: Display;
    type Input: InputDevice;
    type Clock: Clock;

    fn display(&mut self) -> &mut Self::Display;
    fn input(&mut self) -> &mut Self::Input;
    fn clock(&self) -> &Self::Clock;
}
