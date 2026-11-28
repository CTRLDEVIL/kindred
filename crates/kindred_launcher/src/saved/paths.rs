use std::path::PathBuf;

use kindred_launcher_core::config::{
    ConfigHome, cache_dir as cache_dir_of, config_dir as config_dir_of,
    config_path as config_path_of, data_dir as data_dir_of,
    main_config_path as main_config_path_of, migrate_app_folders as migrate_app_folders_of,
    process_config_home as process_config_home_of,
};
use kindred_launcher_core::logs::logs_dir as logs_dir_of;

use crate::setup::identity;

const SETUP_FOLDER_NAME: &str = "setup";

pub fn config_dir() -> Option<PathBuf> {
    config_dir_of(identity())
}

pub fn config_path() -> Option<PathBuf> {
    config_path_of(identity())
}

pub fn main_config_path() -> Option<PathBuf> {
    main_config_path_of(identity())
}

pub fn cache_dir() -> Option<PathBuf> {
    cache_dir_of(identity())
}

pub fn data_dir() -> Option<PathBuf> {
    data_dir_of(identity())
}

pub fn setup_work_dir(game_id: &str) -> Option<PathBuf> {
    data_dir().map(|dir| dir.join(SETUP_FOLDER_NAME).join(game_id))
}

pub fn logs_dir() -> Option<PathBuf> {
    logs_dir_of(identity())
}

pub fn process_config_home() -> Option<&'static ConfigHome> {
    process_config_home_of(identity())
}

pub fn migrate_app_folders() {
    migrate_app_folders_of(identity());
}
