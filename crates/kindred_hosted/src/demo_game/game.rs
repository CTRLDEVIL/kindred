pub(crate) struct DemoGame {
    pub(super) frames: u64,
    pub(super) visible_frames: u64,
}

impl DemoGame {
    pub(crate) fn new() -> Self {
        crate::demo_game::demo_schema::register_demo_schema(kindred_hook::panels::panel_hub());
        Self {
            frames: 0,
            visible_frames: 0,
        }
    }
}
