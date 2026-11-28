pub const EXE_PLACEHOLDER: &str = "{exe}";
pub const GAME_DIR_PLACEHOLDER: &str = "{game_dir}";
pub const HOME_PLACEHOLDER: &str = "{home}";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaunchMethod {
    SteamProton,
    Custom(CustomLaunch),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CustomLaunch {
    pub program: &'static str,
    pub args: &'static [&'static str],
    pub env: &'static [(&'static str, &'static str)],
    pub working_dir: WorkingDir,
    pub prefix_dir: Option<&'static str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkingDir {
    GameDir,
    Path(&'static str),
}

pub fn expand_placeholders(template: &str, exe: &str, game_dir: &str, home: &str) -> String {
    template
        .replace(EXE_PLACEHOLDER, exe)
        .replace(GAME_DIR_PLACEHOLDER, game_dir)
        .replace(HOME_PLACEHOLDER, home)
}
