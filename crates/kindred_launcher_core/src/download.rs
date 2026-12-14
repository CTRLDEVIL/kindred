mod error;
mod manifest;
mod queue;
mod transfer;

pub use error::FailureKind;
pub use manifest::{Manifest, ManifestFile, fetch_manifest, parse_manifest};
pub use queue::{DownloadQueue, FileState, QueueEvent};
pub use transfer::{
    FileJob, StopFlags, TransferEnd, TransferEvent, TransferFailure, TransferSettings, remove_part,
    transfer_file, transfer_file_unless_cancelled,
};

pub const PART_SUFFIX: &str = ".part";
pub const PART_RECORD_SUFFIX: &str = ".part.json";
pub const MANIFEST_VERSION: u32 = 1;
pub const DEFAULT_ATTEMPTS: usize = 5;
pub const DEFAULT_RETRY_MIN_DELAY_SECONDS: u64 = 1;
pub const DEFAULT_RETRY_MAX_DELAY_SECONDS: u64 = 30;
pub const DEFAULT_STALL_TIMEOUT_SECONDS: u64 = 30;
pub const DEFAULT_FILES_AT_ONCE: usize = 3;
pub const MAX_FILES_AT_ONCE: usize = 8;
