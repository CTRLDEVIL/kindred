use kindred_hook::panels::{PANEL_RECV_BAD_POINTER, panel_hub};

#[expect(
    unsafe_code,
    reason = "a game calls this export through a raw pointer and capacity"
)]
#[unsafe(no_mangle)]
pub extern "C" fn kindred_panel_recv(buf: *mut u8, cap: usize) -> isize {
    if cap == 0 {
        return panel_hub().next_game_frame(&mut []);
    }
    if buf.is_null() {
        return PANEL_RECV_BAD_POINTER;
    }
    // SAFETY: the game promises `buf` points at `cap` writable bytes for this call.
    let out = unsafe { core::slice::from_raw_parts_mut(buf, cap) };
    panel_hub().next_game_frame(out)
}
