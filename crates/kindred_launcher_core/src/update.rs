mod apply;
mod build_env;
mod build_identity;
mod changes;
mod channel;
mod check;
mod decision;
mod error;
mod fetch;
mod files;
mod manifest;
mod payload;
mod reinstall;
mod signature;
mod source;
mod whats_new;

pub use apply::{
    apply_hook_update, apply_hook_update_with_payload, apply_update, apply_update_with_payload,
    restore_hook_dll, swap_in_hook_dll,
};
pub use build_env::new_name_or_old;
pub use changes::{
    ChangeEntry, ChangeKind, ChangelogItem, ChangelogSection, changelog_sections,
    lenient_changelog, lenient_changes, parse_changelog_text, release_notes_for_sections,
    release_notes_text,
};
pub use channel::{
    BuildConfig, BuildInputs, Channel, build_config, channel_label, has_dev_channel,
    own_channel_label, resolve_build_config,
};
pub use check::{AvailableUpdate, check_for_update, check_source_for_update, fetch_release};
pub use decision::{
    OwnBuild, compare_build, is_newer, is_own_newer, own_build, own_build_name,
    runs_from_cargo_target_dir, short_commit, version_is_later,
};
pub use error::UpdateError;
pub use fetch::{base_url_of, http_get};
pub use files::{download_verified, verify_file, with_query};
pub use manifest::{
    FileKind, GameFile, GameHook, Manifest, ManifestFile, UpdatePlan, parse_manifest, pick_files,
};
pub use payload::{
    PayloadTarget, StagedPayload, SwappedPayload, ensure_game_payload,
    ensure_game_payload_for_build, ensure_missing_hooks, ensure_missing_hooks_for_build,
    install_game_payload, payload_running, stage_game_payload,
};
pub use reinstall::{ReinstallDecision, reinstall_decision, untouched_install_line};
pub use signature::verify_manifest_signature;
pub use source::{UpdateSource, is_github_source};
pub use whats_new::WhatsNew;

pub const CHANGES_SCHEMA_VERSION: u32 = 1;
pub const WHATS_NEW_FILE_NAME: &str = "whats_new.json";
pub const RELEASE_CHANNEL_NAME: &str = "release";
pub const MANIFEST_SIGNATURE_SUFFIX: &str = ".sig";
pub const MAX_MANIFEST_BYTES: u64 = 64 * 1024;
pub const MAX_GITHUB_RELEASE_BYTES: u64 = 1024 * 1024;
pub const GITHUB_SOURCE_PREFIX: &str = "github:";
pub const GITHUB_API_BASE: &str = "https://api.github.com";
pub const RELEASE_MANIFEST_NAME: &str = "manifest.json";
pub const HTTP_TIMEOUT_SECONDS: u64 = 60;
pub const SHORT_COMMIT_LENGTH: usize = 7;
pub const STAGING_DIR_NAME: &str = "rc_update_staging";
pub const OLD_HOOK_DLL_SUFFIX: &str = ".old";
pub const PAYLOAD_STAGED_SUFFIX: &str = ".new";
