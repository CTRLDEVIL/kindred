mod location;
mod rotate;
mod upload;
mod writer;

pub use crate::wine_path::unix_to_wine_path as path_as_the_game_sees_it;
pub use location::logs_dir;
pub use rotate::rotate_log;
pub use upload::{
    UploadJob, UploadOutcome, bundle_signature, gzip_bundle_of, list_log_entries, put_logs,
    read_sent_marker, run_upload, unix_seconds, write_sent_marker,
};
pub use writer::LogWriter;

pub const ROTATION_LOCK_SUFFIX: &str = ".lock";
pub const LOG_FILES_KEPT: usize = 5;
pub const LAUNCHER_LOG_BEFORE_ROLE: &str = "launcher.log";
pub const SENT_MARKER_FILE_NAME: &str = "logs-sent.txt";
pub const SENT_SIGNATURE_FILE_NAME: &str = "logs-sent-signature.txt";
