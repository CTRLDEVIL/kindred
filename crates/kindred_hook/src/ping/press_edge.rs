#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PressEdge {
    was_down: bool,
}

impl PressEdge {
    pub const fn new() -> Self {
        Self { was_down: false }
    }

    pub fn pressed_now(&mut self, down: bool) -> bool {
        let edge = down && !self.was_down;
        self.was_down = down;
        edge
    }
}
