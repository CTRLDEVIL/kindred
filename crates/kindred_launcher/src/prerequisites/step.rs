use std::path::PathBuf;

use kindred_launcher_core::prerequisites::{Prerequisite, Requirement, Status, status};

use crate::prerequisites::worker::{Event, Worker};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ItemStatus {
    Missing,
    Downloading { done: u64, total: Option<u64> },
    Verified,
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepAction {
    None,
    Fetch,
    Cancel,
}

#[derive(Debug, Clone)]
pub struct Entry {
    pub prerequisite: Prerequisite,
    pub status: ItemStatus,
    pub wanted: bool,
}

#[derive(Default)]
pub struct PrerequisiteStep {
    entries: Vec<Entry>,
    base_dir: Option<PathBuf>,
    worker: Option<Worker>,
}

impl PrerequisiteStep {
    pub fn new(items: Vec<Prerequisite>, base_dir: Option<PathBuf>) -> Self {
        let mut step = Self::default();
        step.replace(items, base_dir);
        step
    }

    pub fn replace(&mut self, items: Vec<Prerequisite>, base_dir: Option<PathBuf>) {
        if self.busy() {
            return;
        }
        let earlier = std::mem::take(&mut self.entries);
        self.entries = items
            .into_iter()
            .map(|prerequisite| {
                let wanted = earlier
                    .iter()
                    .find(|entry| entry.prerequisite.id == prerequisite.id)
                    .map_or(prerequisite.requirement == Requirement::Required, |entry| {
                        entry.wanted
                    });
                Entry {
                    prerequisite,
                    status: ItemStatus::Missing,
                    wanted,
                }
            })
            .collect();
        self.base_dir = base_dir;
        self.recheck();
    }

    pub fn recheck(&mut self) {
        let Some(base_dir) = self.base_dir.clone() else {
            return;
        };
        for entry in &mut self.entries {
            if matches!(entry.status, ItemStatus::Downloading { .. }) {
                continue;
            }
            if status(&entry.prerequisite, &base_dir) == Status::Installed {
                entry.status = ItemStatus::Verified;
            } else if entry.status == ItemStatus::Verified {
                entry.status = ItemStatus::Missing;
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn busy(&self) -> bool {
        self.worker.is_some()
    }

    pub fn set_wanted(&mut self, id: &str, wanted: bool) {
        if let Some(entry) = self.entry_mut(id) {
            entry.wanted = wanted;
        }
    }

    pub fn set_status(&mut self, id: &str, status: ItemStatus) {
        if let Some(entry) = self.entry_mut(id) {
            entry.status = status;
        }
    }

    pub fn required_ready(&self) -> bool {
        self.entries
            .iter()
            .filter(|entry| entry.prerequisite.requirement == Requirement::Required)
            .all(|entry| entry.status == ItemStatus::Verified)
    }

    pub fn can_fetch(&self) -> bool {
        self.base_dir.is_some() && !self.busy() && !self.pending().is_empty()
    }

    pub fn start(&mut self, user_agent: String, repaint: impl Fn() + Send + 'static) {
        let Some(base_dir) = self.base_dir.clone() else {
            return;
        };
        let pending = self.pending();
        if self.busy() || pending.is_empty() {
            return;
        }
        for entry in &mut self.entries {
            if pending.iter().any(|item| item.id == entry.prerequisite.id) {
                entry.status = ItemStatus::Downloading {
                    done: 0,
                    total: entry.prerequisite.artifact.size,
                };
            }
        }
        self.worker = Some(Worker::spawn(pending, base_dir, user_agent, repaint));
    }

    pub fn cancel(&self) {
        if let Some(worker) = &self.worker {
            worker.cancel();
        }
    }

    pub fn poll(&mut self) -> Vec<String> {
        let mut lines = Vec::new();
        while let Some(event) = self.worker.as_ref().and_then(Worker::try_event) {
            match event {
                Event::Progress { id, done } => {
                    if let Some(entry) = self.entry_mut(&id)
                        && let ItemStatus::Downloading { total, .. } = entry.status
                    {
                        entry.status = ItemStatus::Downloading { done, total };
                    }
                }
                Event::Verified { id } => {
                    lines.push(format!("{id}: verified"));
                    self.set_status(&id, ItemStatus::Verified);
                }
                Event::Cancelled { id } => {
                    lines.push(format!("{id}: cancelled"));
                    self.set_status(&id, ItemStatus::Missing);
                }
                Event::Failed { id, message } => {
                    lines.push(format!("{id}: {message}"));
                    self.set_status(&id, ItemStatus::Failed(message));
                }
                Event::End => {
                    self.worker = None;
                    self.release_unfinished();
                }
            }
        }
        lines
    }

    fn release_unfinished(&mut self) {
        for entry in &mut self.entries {
            if matches!(entry.status, ItemStatus::Downloading { .. }) {
                entry.status = ItemStatus::Missing;
            }
        }
    }

    fn pending(&self) -> Vec<Prerequisite> {
        self.entries
            .iter()
            .filter(|entry| entry.wanted && entry.status != ItemStatus::Verified)
            .map(|entry| entry.prerequisite.clone())
            .collect()
    }

    fn entry_mut(&mut self, id: &str) -> Option<&mut Entry> {
        self.entries
            .iter_mut()
            .find(|entry| entry.prerequisite.id == id)
    }
}
