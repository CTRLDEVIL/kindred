use crate::settings::SettingValue;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingKind {
    Path { dir: bool },
    Bool,
    Choice { options: &'static [&'static str] },
    Text,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingField {
    pub id: &'static str,
    pub label: &'static str,
    pub kind: SettingKind,
    pub default: SettingValue,
    pub advanced: bool,
    pub group: Option<&'static str>,
}

impl SettingField {
    pub fn path(id: &'static str, label: &'static str, dir: bool, default: &str) -> Self {
        Self::new(id, label, SettingKind::Path { dir }, default)
    }

    pub fn bool(id: &'static str, label: &'static str, default: bool) -> Self {
        Self {
            id,
            label,
            kind: SettingKind::Bool,
            default: SettingValue::Bool(default),
            advanced: false,
            group: None,
        }
    }

    pub fn choice(
        id: &'static str,
        label: &'static str,
        options: &'static [&'static str],
        default: &str,
    ) -> Self {
        Self::new(id, label, SettingKind::Choice { options }, default)
    }

    pub fn text(id: &'static str, label: &'static str, default: &str) -> Self {
        Self::new(id, label, SettingKind::Text, default)
    }

    pub fn advanced(mut self) -> Self {
        self.advanced = true;
        self
    }

    pub fn group(mut self, group: &'static str) -> Self {
        self.group = Some(group);
        self
    }

    fn new(id: &'static str, label: &'static str, kind: SettingKind, default: &str) -> Self {
        Self {
            id,
            label,
            kind,
            default: SettingValue::Text(default.to_owned()),
            advanced: false,
            group: None,
        }
    }

    pub fn accepts(&self, value: &SettingValue) -> bool {
        match (&self.kind, value) {
            (SettingKind::Bool, SettingValue::Bool(_))
            | (SettingKind::Text | SettingKind::Path { .. }, SettingValue::Text(_)) => true,
            (SettingKind::Choice { options }, SettingValue::Text(text)) => {
                options.contains(&text.as_str())
            }
            _ => false,
        }
    }

    pub fn value_or_default(&self, stored: Option<&SettingValue>) -> SettingValue {
        match stored {
            Some(value) if self.accepts(value) => value.clone(),
            _ => self.default.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_default_to_non_advanced_and_ungrouped() {
        let path = SettingField::path("dir", "Dir", true, "/tmp");
        let toggle = SettingField::bool("flag", "Flag", false);
        let choice = SettingField::choice("mode", "Mode", &["a", "b"], "a");
        let text = SettingField::text("note", "Note", "");

        for field in [&path, &toggle, &choice, &text] {
            assert!(!field.advanced);
            assert_eq!(field.group, None);
        }
    }

    #[test]
    fn advanced_and_group_builders_preserve_defaults_and_validation() {
        let toggle = SettingField::bool("debug", "Debug", true)
            .advanced()
            .group("Diagnostics");
        let choice = SettingField::choice("threads", "Threads", &["low", "high"], "high")
            .group("Performance")
            .advanced();

        assert!(toggle.advanced);
        assert_eq!(toggle.group, Some("Diagnostics"));
        assert_eq!(toggle.default, SettingValue::Bool(true));
        assert_eq!(toggle.value_or_default(None), SettingValue::Bool(true));
        assert_eq!(
            toggle.value_or_default(Some(&SettingValue::Bool(false))),
            SettingValue::Bool(false)
        );
        assert!(choice.advanced);
        assert_eq!(choice.group, Some("Performance"));
        assert_eq!(
            choice.value_or_default(Some(&SettingValue::Text("invalid".to_owned()))),
            SettingValue::Text("high".to_owned())
        );
    }
}
