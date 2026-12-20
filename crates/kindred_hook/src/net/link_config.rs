use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub const LINK_ENV_SUFFIX: &str = "LINK";
pub const NAME_ENV_SUFFIX: &str = "NAME";
pub const LOG_ENV_SUFFIX: &str = "LOG";
pub const LINK_CONFIG_KEY: &str = "link";
pub const NAME_CONFIG_KEY: &str = "name";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinkFiles {
    pub config_file_name: &'static str,
    pub old_config_file_names: &'static [&'static str],
    pub log_file_name: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    Unreadable(String),
    Invalid(String),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unreadable(message) => {
                write!(formatter, "cannot read the link config file: {message}")
            }
            Self::Invalid(message) => {
                write!(formatter, "the link config file is invalid: {message}")
            }
        }
    }
}

impl std::error::Error for ConfigError {}

impl LinkFiles {
    pub fn read_config_text(&self, folder: &Path) -> Result<Option<String>, ConfigError> {
        let names = std::iter::once(self.config_file_name)
            .chain(self.old_config_file_names.iter().copied());
        for name in names {
            match fs::read_to_string(folder.join(name)) {
                Ok(text) => return Ok(Some(text)),
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(error) => return Err(ConfigError::Unreadable(error.to_string())),
            }
        }
        Ok(None)
    }

    pub fn resolve_log_path(
        &self,
        from_environment: Option<String>,
        from_config: impl FnOnce() -> Option<String>,
    ) -> String {
        from_environment
            .filter(|path| !path.trim().is_empty())
            .or_else(|| from_config().filter(|path| !path.trim().is_empty()))
            .unwrap_or_else(|| self.log_file_name.to_owned())
    }
}

pub fn game_folder() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
}

pub fn parse_env_number<T: std::str::FromStr>(key: &str, text: &str) -> Result<T, ConfigError> {
    text.trim()
        .parse()
        .map_err(|_| ConfigError::Invalid(format!("{key} is not a number: {text}")))
}

pub fn parse_env_flag(key: &str, text: &str) -> Result<bool, ConfigError> {
    match text.trim().to_ascii_lowercase().as_str() {
        "1" | "true" => Ok(true),
        "0" | "false" => Ok(false),
        _ => Err(ConfigError::Invalid(format!(
            "{key} must be 1, 0, true or false: {text}"
        ))),
    }
}
