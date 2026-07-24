pub trait Display {
    fn flush(&mut self, buffer: &[u8; 1024]);
}
