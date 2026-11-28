pub const RESTART_TAB_ARGUMENT: &str = "--tab";
pub const RESTART_TAB_SETTINGS: &str = "settings";
pub const RESTART_TAB_LOGS: &str = "logs";
pub const RESTART_UPDATED_ARGUMENT: &str = "--updated";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RestartRequest {
    pub tab: Option<String>,
    pub updated_to: Option<String>,
}

impl RestartRequest {
    pub fn from_arguments(arguments: &[String]) -> Self {
        let value_of = |name: &str| {
            arguments
                .iter()
                .position(|argument| argument == name)
                .and_then(|index| arguments.get(index + 1))
                .cloned()
        };
        Self {
            tab: value_of(RESTART_TAB_ARGUMENT),
            updated_to: value_of(RESTART_UPDATED_ARGUMENT),
        }
    }
}
