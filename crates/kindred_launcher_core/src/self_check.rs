mod build;
mod launch;
mod report;

pub use build::{add_build_lines, add_build_section};
pub use launch::add_launch_section;
pub use report::{CheckLine, CheckSection, SelfCheckReport};

pub const SELF_CHECK_ARGUMENT: &str = "--self-check";
pub const SELF_CHECK_READY_EXIT_CODE: i32 = 0;
pub const SELF_CHECK_MISSING_EXIT_CODE: i32 = 1;
pub const SHOWN_ENV_VALUE_NAMES: [&str; 11] = [
    "WINEPREFIX",
    "PROTONPATH",
    "GAMEID",
    "PROTON_LOG",
    "MANGOHUD",
    "STEAM_COMPAT_DATA_PATH",
    "STEAM_COMPAT_CLIENT_INSTALL_PATH",
    "STEAM_COMPAT_INSTALL_PATH",
    "STEAM_COMPAT_LIBRARY_PATHS",
    "STEAM_COMPAT_TOOL_PATHS",
    "STEAM_COMPAT_APP_ID",
];
