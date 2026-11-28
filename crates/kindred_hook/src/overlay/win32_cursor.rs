use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::UI::WindowsAndMessaging::{ClipCursor, GetClipCursor, ShowCursor};

use crate::overlay_input::{CursorBackend, ScreenRect};

pub(super) struct Win32Cursor;

impl CursorBackend for Win32Cursor {
    #[expect(unsafe_code, reason = "reads the current cursor clip rectangle")]
    fn clip_rect(&mut self) -> Option<ScreenRect> {
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        // SAFETY: `rect` is a valid RECT the call fills in.
        let read = unsafe { GetClipCursor(&mut rect) };
        (read != 0).then_some(ScreenRect {
            left: rect.left,
            top: rect.top,
            right: rect.right,
            bottom: rect.bottom,
        })
    }

    #[expect(unsafe_code, reason = "sets or releases the cursor clip rectangle")]
    fn set_clip(&mut self, rect: Option<ScreenRect>) {
        let native = rect.map(|rect| RECT {
            left: rect.left,
            top: rect.top,
            right: rect.right,
            bottom: rect.bottom,
        });
        let pointer = native
            .as_ref()
            .map_or(core::ptr::null(), core::ptr::from_ref);
        // SAFETY: the pointer is null or points at `native`, which outlives the call.
        unsafe { ClipCursor(pointer) };
    }

    #[expect(unsafe_code, reason = "adjusts the cursor display counter")]
    fn show_cursor(&mut self, show: bool) -> i32 {
        // SAFETY: ShowCursor has no preconditions.
        unsafe { ShowCursor(i32::from(show)) }
    }
}
