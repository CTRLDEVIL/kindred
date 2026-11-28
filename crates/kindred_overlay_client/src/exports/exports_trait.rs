pub trait Exports: Send + Sync {
    fn start(&self, config: &[u8]) -> i32;
    fn send(&self, frames: &[u8]) -> i32;
    fn recv(&self, buf: &mut [u8]) -> isize;
}
