use crate::overlay_input::OverlayHotkey;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct InputOptions {
    pub hotkey: OverlayHotkey,
    pub mute_xinput: bool,
}
