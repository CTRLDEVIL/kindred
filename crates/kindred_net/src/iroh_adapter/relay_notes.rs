use std::sync::{Mutex, PoisonError};
use std::time::Instant;

use crate::progress::{LinkProgress, ProgressSink};

#[derive(Default)]
struct NotesState {
    sink: Option<ProgressSink>,
    told: Vec<(Instant, LinkProgress)>,
}

/// What the relay governor decided, kept so that a session's fresh progress sink still hears it.
#[derive(Default)]
pub(super) struct RelayNotes {
    state: Mutex<NotesState>,
}

impl RelayNotes {
    pub(super) fn note(&self, progress: LinkProgress) {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let now = Instant::now();
        if let Some(sink) = &state.sink {
            sink.send_at(now, progress.clone());
        }
        state.told.push((now, progress));
    }

    pub(super) fn attach(&self, sink: ProgressSink) {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        for (at, progress) in &state.told {
            sink.send_at(*at, progress.clone());
        }
        state.sink = Some(sink);
    }
}
