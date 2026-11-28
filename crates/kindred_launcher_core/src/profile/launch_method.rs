use crate::profile::LaunchWrapper;

pub const EXE_PLACEHOLDER: &str = "{exe}";
pub const GAME_DIR_PLACEHOLDER: &str = "{game_dir}";
pub const HOME_PLACEHOLDER: &str = "{home}";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LaunchMethod {
    SteamProton,
    Custom(CustomLaunch),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomLaunch {
    pub program: String,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    pub working_dir: WorkingDir,
    pub prefix_dir: Option<String>,
    pub wrapper: LaunchWrapper,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkingDir {
    GameDir,
    Path(String),
}

impl CustomLaunch {
    pub fn new(program: impl Into<String>) -> Self {
        Self {
            program: program.into(),
            args: Vec::new(),
            env: Vec::new(),
            working_dir: WorkingDir::GameDir,
            prefix_dir: None,
            wrapper: LaunchWrapper::None,
        }
    }
}

pub fn expand_placeholders(template: &str, exe: &str, game_dir: &str, home: &str) -> String {
    template
        .replace(EXE_PLACEHOLDER, exe)
        .replace(GAME_DIR_PLACEHOLDER, game_dir)
        .replace(HOME_PLACEHOLDER, home)
}
