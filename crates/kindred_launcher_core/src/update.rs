mod apply;
mod build_env;
mod channel;
mod check;
mod decision;
mod error;
mod fetch;
mod files;
mod manifest;
mod reinstall;
mod signature;

pub use apply::{apply_hook_update, apply_update, restore_hook_dll, swap_in_hook_dll};
pub use build_env::new_name_or_old;
pub use channel::{
    BuildConfig, BuildInputs, Channel, build_config, channel_label, own_channel_label,
    resolve_build_config,
};
pub use check::{AvailableUpdate, check_for_update};
pub use decision::{OwnBuild, is_newer, own_build, short_commit};
pub use error::UpdateError;
pub use fetch::{base_url_of, http_get};
pub use files::{download_verified, verify_file, with_query};
pub use manifest::{
    FileKind, GameHook, Manifest, ManifestFile, UpdatePlan, parse_manifest, pick_files,
};
pub use reinstall::{ReinstallDecision, reinstall_decision, untouched_install_line};
pub use signature::verify_manifest_signature;

pub const RELEASE_CHANNEL_NAME: &str = "release";
pub const MANIFEST_SIGNATURE_SUFFIX: &str = ".sig";
pub const MAX_MANIFEST_BYTES: u64 = 64 * 1024;
pub const HTTP_TIMEOUT_SECONDS: u64 = 60;
pub const SHORT_COMMIT_LENGTH: usize = 7;
pub const STAGING_DIR_NAME: &str = "rc_update_staging";
pub const OLD_HOOK_DLL_SUFFIX: &str = ".old";
