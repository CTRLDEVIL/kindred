use std::error::Error;
use std::fmt;

use crate::plain_error::{ErrorCause, cause_of_error, cause_of_text};

const FILE_NOT_FOUND_ADVICE: &str =
    "a file or folder was not found. Check that the game folder is still there, then try again.";
const PERMISSION_DENIED_ADVICE: &str = "the launcher is not allowed to change that file. Check the folder's permissions, then try again.";
const FILE_IN_USE_ADVICE: &str = "a file is in use by another program. Close the game and anything else using it, then try again.";
const DISK_FULL_ADVICE: &str = "the disk is full. Free some space, then try again.";
const NETWORK_DOWN_ADVICE: &str =
    "the server could not be reached. Check your internet connection, then try again.";
const SERVER_ANSWERED_AN_ERROR_ADVICE: &str =
    "the server answered with an error. Try again in a little while.";
const BAD_DOWNLOAD_ADVICE: &str =
    "the download was damaged or did not match what was expected. Try again.";
const UNKNOWN_ADVICE: &str = "The launcher log has the details.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlainError {
    pub player: String,
    pub detail: String,
}

impl fmt::Display for PlainError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.player)
    }
}

impl Error for PlainError {}

impl PlainError {
    pub fn plain(text: impl Into<String>) -> Self {
        let text = text.into();
        Self {
            player: text.clone(),
            detail: text,
        }
    }

    pub fn from_text(what: &str, detail: &str) -> Self {
        plain_error_with_cause(what, cause_of_text(detail), detail)
    }
}

pub fn plain_error(what: &str, error: &(dyn Error + 'static)) -> PlainError {
    plain_error_with_cause(what, cause_of_error(error), &error.to_string())
}

pub fn plain_error_with_cause(what: &str, cause: ErrorCause, detail: &str) -> PlainError {
    PlainError {
        player: player_text(what, cause),
        detail: format!("{what}: {detail}"),
    }
}

fn player_text(what: &str, cause: ErrorCause) -> String {
    let advice = match cause {
        ErrorCause::FileNotFound => FILE_NOT_FOUND_ADVICE,
        ErrorCause::PermissionDenied => PERMISSION_DENIED_ADVICE,
        ErrorCause::FileInUse => FILE_IN_USE_ADVICE,
        ErrorCause::DiskFull => DISK_FULL_ADVICE,
        ErrorCause::NetworkDown => NETWORK_DOWN_ADVICE,
        ErrorCause::ServerAnsweredAnError => SERVER_ANSWERED_AN_ERROR_ADVICE,
        ErrorCause::BadDownload => BAD_DOWNLOAD_ADVICE,
        ErrorCause::Unknown => return format!("Could not {what}. {UNKNOWN_ADVICE}"),
    };
    format!("Could not {what}: {advice}")
}
