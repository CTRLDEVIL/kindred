use crate::EnvPrefixes;

impl EnvPrefixes {
    pub fn old_env_name(&self, name: &str) -> Option<String> {
        name.strip_prefix(self.current)
            .map(|rest| format!("{}{rest}", self.legacy))
    }
}

pub fn old_name_note(old_name: &str, name: &str) -> String {
    format!(
        "env: {old_name} is the old name of {name}; the old name still works, set {name} instead"
    )
}
