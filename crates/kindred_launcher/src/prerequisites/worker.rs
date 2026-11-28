use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};

use kindred_launcher_core::prerequisites::{
    Prerequisite, PrerequisiteError, install_unless_cancelled,
};

pub enum Event {
    Progress { id: String, done: u64 },
    Verified { id: String },
    Cancelled { id: String },
    Failed { id: String, message: String },
    End,
}

pub struct Worker {
    events: Receiver<Event>,
    cancel: Arc<AtomicBool>,
}

impl Worker {
    pub fn spawn(
        items: Vec<Prerequisite>,
        base_dir: PathBuf,
        user_agent: String,
        repaint: impl Fn() + Send + 'static,
    ) -> Self {
        let (sender, events) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        std::thread::spawn(move || {
            for item in &items {
                if flag.load(Ordering::Relaxed) {
                    let _ = sender.send(Event::Cancelled {
                        id: item.id.clone(),
                    });
                    continue;
                }
                let event = fetch_one(item, &base_dir, &user_agent, &flag, &sender, &repaint);
                let _ = sender.send(event);
                repaint();
            }
            let _ = sender.send(Event::End);
            repaint();
        });
        Self { events, cancel }
    }

    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    pub fn try_event(&self) -> Option<Event> {
        match self.events.try_recv() {
            Ok(event) => Some(event),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => Some(Event::End),
        }
    }
}

fn fetch_one(
    item: &Prerequisite,
    base_dir: &std::path::Path,
    user_agent: &str,
    cancel: &AtomicBool,
    sender: &Sender<Event>,
    repaint: &impl Fn(),
) -> Event {
    let id = item.id.clone();
    let mut on_progress = |done: u64| {
        let _ = sender.send(Event::Progress {
            id: item.id.clone(),
            done,
        });
        repaint();
    };
    match install_unless_cancelled(item, base_dir, user_agent, cancel, &mut on_progress) {
        Ok(_) => Event::Verified { id },
        Err(PrerequisiteError::Cancelled(_)) => Event::Cancelled { id },
        Err(error) => Event::Failed {
            id,
            message: error.to_string(),
        },
    }
}
