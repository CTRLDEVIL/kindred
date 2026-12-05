use thiserror::Error;

use crate::plain_error::{ErrorCause, PlainError, plain_error, plain_error_with_cause};

#[derive(Debug, Error)]
pub enum UpdateError {
    #[error("could not reach the update server: {0}")]
    Network(String),
    #[error("update server refused the request ({0})")]
    ServerRefused(u16),
    #[error("the update manifest is not valid: {0}")]
    BadManifest(String),
    #[error("the update manifest signature does not match")]
    BadSignature,
    #[error("the update has no {0} for this system")]
    MissingFile(String),
    #[error("{0} does not match its manifest entry")]
    FileMismatch(String),
    #[error("the server sent an old copy of {0} that does not match its manifest entry")]
    StaleCopy(String),
    #[error("close {0} first: its files cannot be replaced while it runs")]
    GameRunning(String),
    #[error("could not write the update: {0}")]
    Io(String),
}

impl UpdateError {
    /// The error in words a player can act on; `what` is what the launcher tried.
    pub fn plain(&self, what: &str) -> PlainError {
        match self {
            Self::ServerRefused(_) => {
                plain_error_with_cause(what, ErrorCause::ServerAnsweredAnError, &self.to_string())
            }
            Self::BadManifest(_)
            | Self::BadSignature
            | Self::FileMismatch(_)
            | Self::StaleCopy(_) => {
                plain_error_with_cause(what, ErrorCause::BadDownload, &self.to_string())
            }
            Self::MissingFile(_) | Self::GameRunning(_) => PlainError::plain(self.to_string()),
            Self::Network(_) | Self::Io(_) => plain_error(what, self),
        }
    }
}

impl From<std::io::Error> for UpdateError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error.to_string())
    }
}
