use thiserror::Error;

use crate::prerequisites::PrerequisiteError;

#[derive(Debug, Error)]
pub enum SetupError {
    #[error("setup was cancelled")]
    Cancelled,
    #[error("could not access {path}: {message}")]
    Io { path: String, message: String },
    #[error("setup step {id} is not valid: {why}")]
    BadStep { id: String, why: String },
    #[error("the game files do not match: {0}")]
    GameFiles(String),
    #[error("the release could not be installed: {0}")]
    Release(String),
    #[error("the setup command failed: {0}")]
    Command(String),
    #[error(transparent)]
    Prerequisite(PrerequisiteError),
}

impl SetupError {
    pub fn io(path: &std::path::Path, error: &std::io::Error) -> Self {
        Self::Io {
            path: path.display().to_string(),
            message: error.to_string(),
        }
    }

    pub fn bad_step(id: &str, why: &str) -> Self {
        Self::BadStep {
            id: id.to_owned(),
            why: why.to_owned(),
        }
    }
}

impl From<PrerequisiteError> for SetupError {
    fn from(error: PrerequisiteError) -> Self {
        match error {
            PrerequisiteError::Cancelled(_) => Self::Cancelled,
            other => Self::Prerequisite(other),
        }
    }
}
