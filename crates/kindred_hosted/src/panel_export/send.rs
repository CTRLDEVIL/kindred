use kindred_hook::panels::{PANEL_SEND_BAD_POINTER, panel_hub};

#[expect(
    unsafe_code,
    reason = "a game calls this export through a raw pointer and length"
)]
#[unsafe(no_mangle)]
pub extern "C" fn kindred_panel_send(ptr: *const u8, len: usize) -> i32 {
    if len == 0 {
        return 0;
    }
    if ptr.is_null() {
        return PANEL_SEND_BAD_POINTER;
    }
    // SAFETY: the game promises `ptr` points at `len` readable bytes for this call.
    let bytes = unsafe { core::slice::from_raw_parts(ptr, len) };
    panel_hub().accept_frames(bytes)
}
