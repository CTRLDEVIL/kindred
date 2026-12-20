use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use crate::download::MAX_FILES_AT_ONCE;
use crate::download::transfer::{
    FileJob, StopFlags, TransferEnd, TransferEvent, TransferSettings, transfer_file,
};
use crate::plain_error::PlainError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileState {
    Waiting,
    Downloading,
    Checking,
    Done,
    Failed(PlainError),
    Paused,
    Cancelled,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QueueEvent {
    State { index: usize, state: FileState },
    Size { index: usize, size: u64 },
    Bytes { index: usize, done: u64 },
    End { failed: usize },
}

pub struct DownloadQueue {
    stop: Arc<StopFlags>,
    coordinator: JoinHandle<()>,
}

impl DownloadQueue {
    pub fn start(
        files: Vec<FileJob>,
        settings: TransferSettings,
        files_at_once: usize,
        events: Sender<QueueEvent>,
    ) -> Self {
        let stop = Arc::new(StopFlags::default());
        let workers = files_at_once.clamp(1, MAX_FILES_AT_ONCE).min(files.len());
        for index in 0..files.len() {
            let _ = events.send(QueueEvent::State {
                index,
                state: FileState::Waiting,
            });
        }
        let coordinator = {
            let stop = Arc::clone(&stop);
            std::thread::spawn(move || {
                let next = AtomicUsize::new(0);
                let failed = AtomicUsize::new(0);
                // A worker that sees a stop leaves the files it has not started as they are, so
                // the ones still waiting are marked after every worker has stopped.
                let started = Mutex::new(vec![false; files.len()]);
                std::thread::scope(|scope| {
                    for _ in 0..workers {
                        scope.spawn(|| {
                            run_worker(&files, &settings, &stop, &events, &next, &failed, &started);
                        });
                    }
                });
                if stop.cancel.load(Ordering::Relaxed) {
                    let started = started.lock().expect("started flags lock");
                    for (index, _) in started.iter().enumerate().filter(|(_, started)| !**started) {
                        let _ = events.send(QueueEvent::State {
                            index,
                            state: FileState::Cancelled,
                        });
                    }
                }
                let _ = events.send(QueueEvent::End {
                    failed: failed.load(Ordering::Relaxed),
                });
            })
        };
        Self { stop, coordinator }
    }

    pub fn pause(&self) {
        self.stop.pause.store(true, Ordering::Relaxed);
    }

    pub fn cancel(&self) {
        self.stop.cancel.store(true, Ordering::Relaxed);
    }

    pub fn wait(self) {
        let _ = self.coordinator.join();
    }
}

fn run_worker(
    files: &[FileJob],
    settings: &TransferSettings,
    stop: &StopFlags,
    events: &Sender<QueueEvent>,
    next: &AtomicUsize,
    failed: &AtomicUsize,
    started: &Mutex<Vec<bool>>,
) {
    loop {
        if stop.pause.load(Ordering::Relaxed) || stop.cancel.load(Ordering::Relaxed) {
            return;
        }
        let index = next.fetch_add(1, Ordering::Relaxed);
        let Some(job) = files.get(index) else {
            return;
        };
        started.lock().expect("started flags lock")[index] = true;
        let mut on_event = |event: TransferEvent| {
            let _ = events.send(match event {
                TransferEvent::Checking => QueueEvent::State {
                    index,
                    state: FileState::Checking,
                },
                TransferEvent::Downloading => QueueEvent::State {
                    index,
                    state: FileState::Downloading,
                },
                TransferEvent::Size(size) => QueueEvent::Size { index, size },
                TransferEvent::Bytes(done) => QueueEvent::Bytes { index, done },
            });
        };
        // A panic in one transfer must fail that file, not unwind the coordinator and lose End.
        let outcome = catch_unwind(AssertUnwindSafe(|| {
            transfer_file(job, settings, stop, &mut on_event)
        }))
        .unwrap_or_else(|_| {
            Err(PlainError::plain(format!(
                "{} could not be downloaded because of an internal error.",
                job.name
            )))
        });
        let state = match outcome {
            Ok(TransferEnd::Done) => FileState::Done,
            Ok(TransferEnd::Paused) => FileState::Paused,
            Ok(TransferEnd::Cancelled) => FileState::Cancelled,
            Err(error) => {
                failed.fetch_add(1, Ordering::Relaxed);
                FileState::Failed(error)
            }
        };
        let _ = events.send(QueueEvent::State { index, state });
    }
}
