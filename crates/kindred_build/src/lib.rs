mod identity;

pub use identity::{BuildIdentity, emit_build_identity, resolve_build_identity};

pub const CHANNEL_ENV: &str = "KINDRED_BUILD_CHANNEL";
pub const VERSION_ENV: &str = "KINDRED_BUILD_VERSION";
pub const COMMIT_ENV: &str = "KINDRED_BUILD_COMMIT";
pub const COMMIT_TIME_ENV: &str = "KINDRED_BUILD_COMMIT_TIME";
pub const RELEASE_PUBLIC_KEY_HEX_ENV: &str = "KINDRED_BUILD_RELEASE_PUBLIC_KEY_HEX";
pub const DEV_UPDATE_URL_ENV: &str = "KINDRED_BUILD_DEV_UPDATE_URL";
pub const DEV_LOG_TOKEN_ENV: &str = "KINDRED_BUILD_DEV_LOG_TOKEN";
pub const RELEASE_CHANNEL_NAME: &str = "release";
pub const UNKNOWN_COMMIT: &str = "unknown";
pub const UNKNOWN_COMMIT_TIME: &str = "0";
