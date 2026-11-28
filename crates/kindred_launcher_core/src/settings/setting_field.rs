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

    fn new(id: &'static str, label: &'static str, kind: SettingKind, default: &str) -> Self {
        Self {
            id,
            label,
            kind,
            default: SettingValue::Text(default.to_owned()),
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
