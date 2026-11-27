use std::path::PathBuf;

use crate::app_identity::AppIdentity;
use crate::config::{CONFIG_FILE_NAME, process_config_home};

pub fn config_dir(app: &AppIdentity) -> Option<PathBuf> {
    process_config_home(app).map(|home| home.dir.clone())
}

pub fn config_path(app: &AppIdentity) -> Option<PathBuf> {
    config_dir(app).map(|dir| dir.join(CONFIG_FILE_NAME))
}

pub fn cache_dir(app: &AppIdentity) -> Option<PathBuf> {
    dirs::cache_dir().map(|dir| dir.join(app.app_dir_name))
}

pub fn data_dir(app: &AppIdentity) -> Option<PathBuf> {
    dirs::data_dir().map(|dir| dir.join(app.app_dir_name))
}
