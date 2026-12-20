mod error;
mod install;
mod manifest;
mod state;

pub use error::PrerequisiteError;
pub use install::{InstallOutcome, install, install_from_file, install_unless_cancelled};
pub use manifest::{ArchiveMember, Artifact, Payload, Prerequisite, Requirement};
pub use state::{Status, status};

pub(crate) use manifest::{is_https_or_loopback, is_safe_relative};

pub const STATE_DIR_NAME: &str = ".kindred_prerequisites";
pub const RECORD_SUFFIX: &str = ".sha256";
