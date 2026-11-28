use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::setup::{PART_SUFFIX, SETUP_STATE_FORMAT, SetupError, SetupStep};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct DoneStep {
    id: String,
    fingerprint: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetupState {
    format: u32,
    game_dir: String,
    done: Vec<DoneStep>,
}

impl SetupState {
    pub fn empty(game_dir: &Path) -> Self {
        Self {
            format: SETUP_STATE_FORMAT,
            game_dir: game_dir.display().to_string(),
            done: Vec::new(),
        }
    }

    pub fn load(path: &Path, game_dir: &Path) -> Self {
        let saved = std::fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Self>(&bytes).ok());
        saved
            .filter(|state| {
                state.format == SETUP_STATE_FORMAT
                    && state.game_dir == game_dir.display().to_string()
            })
            .unwrap_or_else(|| Self::empty(game_dir))
    }

    pub fn is_recorded(&self, step: &SetupStep) -> bool {
        let fingerprint = step.fingerprint();
        self.done
            .iter()
            .any(|done| done.id == step.id() && done.fingerprint == fingerprint)
    }

    pub fn leaves_work(&self, steps: &[SetupStep]) -> bool {
        steps.iter().any(|step| !self.is_recorded(step))
    }

    pub fn done_ids(&self) -> Vec<String> {
        self.done.iter().map(|done| done.id.clone()).collect()
    }

    pub fn record(&mut self, step: &SetupStep) {
        self.forget(step.id());
        self.done.push(DoneStep {
            id: step.id().to_owned(),
            fingerprint: step.fingerprint(),
        });
    }

    pub fn record_remaining(&mut self, steps: &[SetupStep]) {
        for step in steps {
            if !self.is_recorded(step) {
                self.record(step);
            }
        }
    }

    pub fn forget(&mut self, step_id: &str) {
        self.done.retain(|done| done.id != step_id);
    }

    pub fn save(&self, path: &Path) -> Result<(), SetupError> {
        let bytes = serde_json::to_vec_pretty(self)
            .map_err(|error| SetupError::Release(error.to_string()))?;
        write_atomically(path, &bytes)
    }
}

pub(crate) fn write_atomically(path: &Path, bytes: &[u8]) -> Result<(), SetupError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| SetupError::io(parent, &error))?;
    }
    let mut part_name = path.as_os_str().to_owned();
    part_name.push(PART_SUFFIX);
    let part = std::path::PathBuf::from(part_name);
    std::fs::write(&part, bytes)
        .and_then(|()| std::fs::rename(&part, path))
        .map_err(|error| SetupError::io(path, &error))
}
