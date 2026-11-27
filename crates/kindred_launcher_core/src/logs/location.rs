use std::path::PathBuf;

use crate::app_identity::AppIdentity;
use crate::config::data_dir;
use crate::second_copy::LOGS_FOLDER_NAME;

pub fn logs_dir(app: &AppIdentity) -> Option<PathBuf> {
    data_dir(app).map(|dir| dir.join(LOGS_FOLDER_NAME))
}
