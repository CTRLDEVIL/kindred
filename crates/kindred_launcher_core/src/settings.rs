mod expand;
mod resolved;
mod setting_field;
mod setting_value;

pub use expand::expand_path;
pub use resolved::Settings;
pub use setting_field::{SettingField, SettingKind};
pub use setting_value::SettingValue;

pub const GAME_DIR_SETTING_ID: &str = "game_dir";
pub const PROTON_PATH_SETTING_ID: &str = "proton_path";
pub const PROTON_LOG_SETTING_ID: &str = "proton_log";
pub const MANGOHUD_SETTING_ID: &str = "mangohud";
pub const ISOLATE_NETWORK_SETTING_ID: &str = "isolate_network";
pub const ISOLATION_NAMES_SETTING_ID: &str = "isolation_names";
pub const REFUSE_WITH_STEAM_SETTING_ID: &str = "refuse_while_steam_runs";
