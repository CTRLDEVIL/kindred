#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnvPrefixes {
    pub current: &'static str,
    pub legacy: &'static str,
}

impl EnvPrefixes {
    pub fn env_name(&self, suffix: &str) -> String {
        format!("{}{suffix}", self.current)
    }
}
