pub(crate) struct DemoGame {
    pub(super) frames: u64,
    pub(super) visible_frames: u64,
}

impl DemoGame {
    pub(crate) fn new() -> Self {
        Self {
            frames: 0,
            visible_frames: 0,
        }
    }
}
