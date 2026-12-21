mod bundle;
mod dev_bundle;
mod endpoint;
mod gzip;
mod name;
mod os_info;
mod select;
mod sent_marker;

pub use bundle::{BundleFile, BundleHeader, build_bundle};
pub use dev_bundle::{
    DevLogFile, DevLogIncluded, DevLogMeta, DevLogSkipped, collect_dev_log_files,
    dev_logs_signature, pack_dev_log_bundle, post_dev_logs,
};
pub use endpoint::{dev_log_upload_enabled, dev_logs_url, log_upload_offered, origin_of, upload_url};
pub use gzip::{gunzip_text, gzip_text};
pub use name::{is_allowed_upload_name, is_valid_install_id, new_install_id, upload_file_name};
pub use os_info::{
    OsInfo, detect_os_info, detect_wine_proton_from_env, format_os_summary,
    parse_os_release_pretty_name,
};
pub use select::{LogFileEntry, is_run_log_name, pick_since, pick_unsent, role_of_files};
pub use sent_marker::{parse_sent_marker, render_sent_marker};

pub const LOG_FILE_TAIL_CAP_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_UPLOAD_BODY_BYTES: usize = 16 * 1024 * 1024;
pub const UPLOAD_TOKEN_HEADER: &str = "X-Upload-Token";
pub const UPLOAD_TIMEOUT_SECONDS: u64 = 30;
pub const UPLOAD_PATH_PREFIX: &str = "logs";
pub const UPLOAD_NAME_SUFFIX: &str = ".log.gz";
pub const MAX_UPLOAD_NAME_STEM_LENGTH: usize = 48;
pub const INSTALL_ID_LENGTH: usize = 32;
pub const NO_ROLE_NAME: &str = "launcher";
pub const DEV_LOG_PATH_SEGMENT: &str = "logs";
pub const DEV_LOG_META_NAME: &str = "meta.json";
pub const DEV_LOG_SENT_SIGNATURE_FILE_NAME: &str = "dev-logs-sent-signature.txt";
pub const DEV_LOG_LIVE_LAUNCHER_ARCHIVE_NAME: &str = "logs/launcher.log";
pub const DEV_LOG_FILE_TAIL_CAP_BYTES: u64 = 8 * 1024 * 1024;
pub const DEV_LOG_TOTAL_CAP_BYTES: u64 = 32 * 1024 * 1024;
pub const DEV_LOG_MAX_BODY_BYTES: usize = 24 * 1024 * 1024;
pub const DEV_LOG_CONNECT_TIMEOUT_SECONDS: u64 = 5;
pub const DEV_LOG_TIMEOUT_SECONDS: u64 = 30;
pub const DEV_LOG_HEADER_APP: &str = "X-Dev-Log-App";
pub const DEV_LOG_HEADER_OS: &str = "X-Dev-Log-OS";
pub const DEV_LOG_HEADER_TIMESTAMP: &str = "X-Dev-Log-Timestamp";
pub const DEV_LOG_HEADER_TRIGGER: &str = "X-Dev-Log-Trigger";
