use std::sync::atomic::{AtomicBool, Ordering};

pub const XINPUT_ERROR_SUCCESS: u32 = 0;

static XINPUT_MUTED: AtomicBool = AtomicBool::new(false);

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct XinputGamepad {
    pub buttons: u16,
    pub left_trigger: u8,
    pub right_trigger: u8,
    pub thumb_left_x: i16,
    pub thumb_left_y: i16,
    pub thumb_right_x: i16,
    pub thumb_right_y: i16,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct XinputState {
    pub packet_number: u32,
    pub gamepad: XinputGamepad,
}

pub fn neutralize(state: &mut XinputState) {
    state.gamepad = XinputGamepad::default();
}

pub fn set_xinput_muted(muted: bool) {
    XINPUT_MUTED.store(muted, Ordering::Relaxed);
}

pub fn xinput_is_muted() -> bool {
    XINPUT_MUTED.load(Ordering::Relaxed)
}
