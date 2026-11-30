mod collect;
mod name;
mod pack;
mod skip;
mod upload;

use std::path::PathBuf;

pub use collect::{Found, Skipped, expand_extra, walk_dir, wildcard_match};
pub use name::{send_logs_app_segment, send_logs_file_name, send_logs_id, send_logs_url};
pub use pack::{PackInputs, Packed, pack_send_logs};
pub use skip::{binary_extension_reason, executable_magic_reason, secret_name_reason};
pub use upload::{put_send_logs, send_logs_failure_text};

pub const SEND_LOGS_ARGUMENT: &str = "--send-logs";
pub const SEND_LOGS_KEY_HEADER: &str = "X-Upload-Key";
pub const SEND_LOGS_FILE_CAP_BYTES: u64 = 16 * 1024 * 1024;
pub const SEND_LOGS_TOTAL_CAP_BYTES: u64 = 64 * 1024 * 1024;
pub const SEND_LOGS_TIMEOUT_SECONDS: u64 = 120;
pub const SEND_LOGS_MANIFEST_NAME: &str = "manifest.txt";
pub const SEND_LOGS_FILE_SUFFIX: &str = ".zip";
pub const SEND_LOGS_PLAYER_SEGMENT_MAX_CHARS: usize = 24;
pub const SEND_LOGS_VERSION_SEGMENT_MAX_CHARS: usize = 24;
pub const SEND_LOGS_APP_SEGMENT_MAX_CHARS: usize = 32;
pub const SEND_LOGS_SUFFIX_HEX_CHARS: usize = 4;
pub const SEND_LOGS_WALK_MAX_DEPTH: usize = 8;
pub const SECRET_NAME_PARTS: [&str; 3] = ["key", "secret", "token"];
pub const SECRET_FILE_EXTENSIONS: [&str; 4] = ["pem", "p12", "pfx", "der"];
pub const BINARY_FILE_EXTENSIONS: [&str; 7] = ["dll", "exe", "so", "dylib", "pdb", "sys", "msi"];
pub const LOGS_ARCHIVE_PREFIX: &str = "logs";
pub const CONFIG_ARCHIVE_PREFIX: &str = "config";
pub const DATA_ARCHIVE_PREFIX: &str = "data";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtraPath {
    pub folder: &'static str,
    pub pattern: PathBuf,
    pub newest: Option<usize>,
}

impl ExtraPath {
    pub fn all_matching(folder: &'static str, pattern: PathBuf) -> Self {
        Self {
            folder,
            pattern,
            newest: None,
        }
    }

    pub fn newest_matching(folder: &'static str, pattern: PathBuf, count: usize) -> Self {
        Self {
            folder,
            pattern,
            newest: Some(count),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendLogsSpec {
    pub url: &'static str,
    pub key: Option<&'static str>,
    pub extra_paths: Vec<ExtraPath>,
}

impl SendLogsSpec {
    pub fn key_text(&self) -> Option<&'static str> {
        self.key.map(str::trim).filter(|key| !key.is_empty())
    }
}

pub fn send_logs_offered(dev_build: bool, spec: Option<&SendLogsSpec>) -> bool {
    dev_build && spec.is_some_and(|spec| !spec.url.trim().is_empty() && spec.key_text().is_some())
}

pub fn send_logs_requested(arguments: &[String], offered: bool) -> bool {
    offered
        && arguments
            .iter()
            .any(|argument| argument == SEND_LOGS_ARGUMENT)
}
