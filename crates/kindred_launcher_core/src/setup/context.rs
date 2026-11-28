use std::path::PathBuf;
use std::time::Duration;

use crate::proton::WrapperContext;
use crate::setup::{
    CANCEL_GRACE_SECONDS, HASH_CACHE_FILE_NAME, SETUP_STATE_FILE_NAME, STAGING_DIR_NAME,
};

#[derive(Clone, Debug)]
pub struct SetupContext {
    pub game_dir: PathBuf,
    pub exe: String,
    pub home: String,
    pub work_dir: PathBuf,
    pub tools_dir: PathBuf,
    pub prerequisites_dir: PathBuf,
    pub user_agent: String,
    pub cancel_grace: Duration,
    pub wrapper: Option<WrapperContext>,
}

impl SetupContext {
    pub fn new(game_dir: PathBuf, work_dir: PathBuf, user_agent: &str) -> Self {
        Self {
            tools_dir: work_dir.join("tools"),
            prerequisites_dir: game_dir.clone(),
            game_dir,
            exe: String::new(),
            home: String::new(),
            work_dir,
            user_agent: user_agent.to_owned(),
            cancel_grace: Duration::from_secs(CANCEL_GRACE_SECONDS),
            wrapper: None,
        }
    }

    pub fn state_path(&self) -> PathBuf {
        self.work_dir.join(SETUP_STATE_FILE_NAME)
    }

    pub fn hash_cache_path(&self) -> PathBuf {
        self.work_dir.join(HASH_CACHE_FILE_NAME)
    }

    pub fn staging_dir(&self) -> PathBuf {
        self.work_dir.join(STAGING_DIR_NAME)
    }
}
