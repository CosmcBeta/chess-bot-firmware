pub enum InputEvent {
    EncoderTurn(i8), // steps since last scroll - can take from old firmware
    ButtonPress,
    ButtonRelease
}

pub trait InputDevice {
    fn poll(&mut self) -> Option<InputEvent>;
}
