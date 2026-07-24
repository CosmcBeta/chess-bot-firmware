// this is used for time tracking, like how long a screen has been up and stuff like that
pub trait Clock {
    fn millis(&self) -> u32;
}
