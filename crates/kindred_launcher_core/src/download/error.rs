use thiserror::Error;

use crate::plain_error::{ErrorCause, PlainError, plain_error, plain_error_with_cause};

#[derive(Debug, Error)]
pub(super) enum TransferError {
    #[error("the connection failed: {0}")]
    Network(String),
    #[error("the server answered with status {0}")]
    ServerBusy(u16),
    #[error("the server answered with status {0}")]
    Rejected(u16),
    #[error("the connection ended after {received} of {expected} bytes")]
    ShortBody { received: u64, expected: u64 },
    #[error("{0}")]
    Damaged(String),
    #[error("the server answered with a range that does not fit the part already saved")]
    WrongRange,
    #[error("could not write {0}: {1}")]
    Io(String, #[source] std::io::Error),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FailureKind {
    Damaged,
    Write,
    Other,
}

impl TransferError {
    pub(super) fn kind(&self) -> FailureKind {
        match self {
            Self::Damaged(_) => FailureKind::Damaged,
            Self::Io(..) => FailureKind::Write,
            _ => FailureKind::Other,
        }
    }

    pub(super) fn is_retryable(&self) -> bool {
        matches!(
            self,
            Self::Network(_) | Self::ServerBusy(_) | Self::ShortBody { .. } | Self::WrongRange
        )
    }

    pub(super) fn into_plain(self, what: &str) -> PlainError {
        match &self {
            Self::Network(_) | Self::ShortBody { .. } | Self::WrongRange => {
                plain_error_with_cause(what, ErrorCause::NetworkDown, &self.to_string())
            }
            Self::ServerBusy(_) | Self::Rejected(_) => {
                plain_error_with_cause(what, ErrorCause::ServerAnsweredAnError, &self.to_string())
            }
            Self::Damaged(_) => {
                plain_error_with_cause(what, ErrorCause::BadDownload, &self.to_string())
            }
            Self::Io(..) => plain_error(what, &self),
        }
    }
}
