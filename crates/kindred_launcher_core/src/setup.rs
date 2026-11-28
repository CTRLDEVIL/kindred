mod child;
mod context;
mod error;
mod event;
mod fingerprint;
mod hash_cache;
mod protocol;
mod release;
mod release_source;
mod runner;
mod state;
mod step;
mod step_run;
mod verify;

pub use child::run_command;
pub use context::SetupContext;
pub use error::SetupError;
pub use event::{LogLevel, Reporter, SetupEvent, SetupOutcome};
pub use hash_cache::HashCache;
pub use protocol::{ProtocolLine, parse_protocol_line};
pub use release::{ReleaseOutcome, install_release, release_is_installed};
pub use release_source::{DirReleaseSource, HttpReleaseSource, ReleaseSource};
pub use runner::{SetupRunner, run_steps};
pub use state::SetupState;
pub use step::{
    CommandSpec, CommandWrapper, ExpectedFile, PrerequisitesSpec, ReleaseSpec, SetupStep,
    VerifySpec,
};
pub use step_run::{run_step, step_is_still_done};
pub use verify::{VerifyReport, verify_game_files};

pub const SETUP_STATE_FILE_NAME: &str = "setup_state.json";
pub const HASH_CACHE_FILE_NAME: &str = "hash_cache.json";
pub const RELEASE_RECORD_FILE_NAME: &str = ".kindred_release.json";
pub const STAGING_DIR_NAME: &str = "staging";
pub const PART_SUFFIX: &str = ".kindred_part";
pub const SETUP_STATE_FORMAT: u32 = 1;
pub const PROGRESS_PROTOCOL_VERSION: u64 = 1;
pub const CANCEL_GRACE_SECONDS: u64 = 10;
pub const CHILD_POLL_MILLISECONDS: u64 = 50;
pub const HASH_CHUNK_BYTES: usize = 256 * 1024;
pub const HASH_PROGRESS_INTERVAL_BYTES: u64 = 4 * 1024 * 1024;
pub const MAX_SIGNATURE_BYTES: u64 = 1024;
pub const MAX_REPORTED_PROBLEMS: usize = 5;
pub const ZIP_SUFFIX: &str = ".zip";
