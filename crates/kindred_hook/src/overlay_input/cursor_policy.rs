const SHOW_CALLS_LIMIT: u32 = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScreenRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

pub trait CursorBackend {
    fn clip_rect(&mut self) -> Option<ScreenRect>;

    fn set_clip(&mut self, rect: Option<ScreenRect>);

    fn show_cursor(&mut self, show: bool) -> i32;
}

#[derive(Debug, Clone, Copy)]
struct SavedCursor {
    clip: Option<ScreenRect>,
    show_calls: u32,
}

#[derive(Debug, Default)]
pub struct CursorPolicy {
    saved: Option<SavedCursor>,
}

impl CursorPolicy {
    pub fn is_open(&self) -> bool {
        self.saved.is_some()
    }

    pub fn open(&mut self, backend: &mut dyn CursorBackend) {
        if self.saved.is_some() {
            return;
        }
        let clip = backend.clip_rect();
        backend.set_clip(None);
        let mut show_calls = 1;
        let mut display_count = backend.show_cursor(true);
        while display_count < 0 && show_calls < SHOW_CALLS_LIMIT {
            display_count = backend.show_cursor(true);
            show_calls += 1;
        }
        self.saved = Some(SavedCursor { clip, show_calls });
    }

    pub fn keep_released(&self, backend: &mut dyn CursorBackend) {
        if self.saved.is_some() {
            backend.set_clip(None);
        }
    }

    pub fn close(&mut self, backend: &mut dyn CursorBackend) {
        let Some(saved) = self.saved.take() else {
            return;
        };
        for _ in 0..saved.show_calls {
            backend.show_cursor(false);
        }
        if saved.clip.is_some() {
            backend.set_clip(saved.clip);
        }
    }
}
