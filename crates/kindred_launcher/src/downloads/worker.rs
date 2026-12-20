use std::path::Path;
use std::sync::mpsc::{self, Receiver, TryRecvError};

use kindred_launcher_core::download::{
    DownloadQueue, FileJob, ManifestFile, QueueEvent, TransferSettings,
};

pub struct Run {
    queue: DownloadQueue,
    events: Receiver<QueueEvent>,
    rows: Vec<usize>,
}

impl Run {
    pub fn spawn(
        files: &[ManifestFile],
        rows: Vec<usize>,
        folder: &Path,
        user_agent: &str,
        files_at_once: usize,
    ) -> Self {
        let jobs = rows
            .iter()
            .map(|&row| {
                let file = &files[row];
                FileJob {
                    name: file.path.clone(),
                    url: file.url.clone(),
                    destination: folder.join(&file.path),
                    size: file.size,
                    sha256: file.sha256.clone(),
                }
            })
            .collect();
        let (sender, events) = mpsc::channel();
        let queue = DownloadQueue::start(
            jobs,
            TransferSettings::new(user_agent),
            files_at_once,
            sender,
        );
        Self {
            queue,
            events,
            rows,
        }
    }

    pub fn rows(&self) -> &[usize] {
        &self.rows
    }

    pub fn pause(&self) {
        self.queue.pause();
    }

    pub fn cancel(&self) {
        self.queue.cancel();
    }

    pub fn poll(self) -> (Vec<QueueEvent>, Option<Self>) {
        let mut events = Vec::new();
        loop {
            let event = match self.events.try_recv() {
                Ok(event) => event,
                Err(TryRecvError::Empty) => return (events, Some(self)),
                // The queue's thread died without sending End, so the run is over.
                Err(TryRecvError::Disconnected) => return (events, None),
            };
            events.push(match event {
                QueueEvent::State { index, state } => QueueEvent::State {
                    index: self.rows[index],
                    state,
                },
                QueueEvent::Size { index, size } => QueueEvent::Size {
                    index: self.rows[index],
                    size,
                },
                QueueEvent::Bytes { index, done } => QueueEvent::Bytes {
                    index: self.rows[index],
                    done,
                },
                // End is sent after every worker has stopped, so this join returns at once.
                QueueEvent::End { .. } => {
                    self.queue.wait();
                    return (events, None);
                }
            });
        }
    }
}
