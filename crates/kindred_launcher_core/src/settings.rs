mod expand;
mod resolved;
mod setting_field;
mod setting_value;

pub use expand::expand_path;
pub use resolved::Settings;
pub use setting_field::{SettingField, SettingKind};
pub use setting_value::SettingValue;

pub const GAME_DIR_SETTING_ID: &str = "game_dir";
