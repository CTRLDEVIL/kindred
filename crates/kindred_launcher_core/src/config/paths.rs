use std::path::PathBuf;

use crate::app_identity::AppIdentity;
use crate::config::{CONFIG_DIR_ENV_SUFFIX, CONFIG_FILE_NAME, process_config_home};

pub fn config_dir(app: &AppIdentity) -> Option<PathBuf> {
    process_config_home(app).map(|home| home.dir.clone())
}

pub fn config_path(app: &AppIdentity) -> Option<PathBuf> {
    config_dir(app).map(|dir| dir.join(CONFIG_FILE_NAME))
}

pub fn main_config_path(app: &AppIdentity) -> Option<PathBuf> {
    let override_dir = app
        .env_prefixes
        .read_env_os_noting_old_name(CONFIG_DIR_ENV_SUFFIX, |note| eprintln!("{note}"))
        .filter(|dir| !dir.is_empty());
    let dir = match override_dir {
        Some(dir) => PathBuf::from(dir),
        None => dirs::config_dir()?.join(app.app_dir_name),
    };
    Some(dir.join(CONFIG_FILE_NAME))
}

pub fn cache_dir(app: &AppIdentity) -> Option<PathBuf> {
    dirs::cache_dir().map(|dir| dir.join(app.app_dir_name))
}

pub fn data_dir(app: &AppIdentity) -> Option<PathBuf> {
    dirs::data_dir().map(|dir| dir.join(app.app_dir_name))
}
