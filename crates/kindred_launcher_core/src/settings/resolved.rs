use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::settings::{GAME_DIR_SETTING_ID, SettingField, SettingKind, SettingValue, expand_path};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Resolved {
    Path(String),
    Bool(bool),
    Choice(String),
    Text(String),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Settings {
    values: BTreeMap<String, Resolved>,
}

impl Settings {
    pub fn resolve(
        fields: &[SettingField],
        stored: &BTreeMap<String, SettingValue>,
        home: &str,
        game_dir: Option<&Path>,
    ) -> Self {
        let declared_game_dir = fields
            .iter()
            .find(|field| field.id == GAME_DIR_SETTING_ID)
            .and_then(|field| text_of(&field.value_or_default(stored.get(field.id))))
            .map(|text| expand_path(&text, home, ""))
            .unwrap_or_default();
        let game_dir_text = game_dir.map_or(declared_game_dir, |dir| dir.display().to_string());
        let values = fields
            .iter()
            .map(|field| {
                let value = field.value_or_default(stored.get(field.id));
                (
                    field.id.to_owned(),
                    resolve_one(field, value, home, &game_dir_text),
                )
            })
            .collect();
        Self { values }
    }

    pub fn path(&self, id: &str) -> Option<PathBuf> {
        match self.values.get(id) {
            Some(Resolved::Path(text)) if !text.is_empty() => Some(PathBuf::from(text)),
            _ => None,
        }
    }

    pub fn bool(&self, id: &str) -> bool {
        matches!(self.values.get(id), Some(Resolved::Bool(true)))
    }

    pub fn choice(&self, id: &str) -> Option<&str> {
        match self.values.get(id) {
            Some(Resolved::Choice(text)) => Some(text),
            _ => None,
        }
    }

    pub fn text(&self, id: &str) -> Option<&str> {
        match self.values.get(id) {
            Some(Resolved::Text(text)) => Some(text),
            _ => None,
        }
    }
}

fn text_of(value: &SettingValue) -> Option<String> {
    match value {
        SettingValue::Text(text) => Some(text.clone()),
        SettingValue::Bool(_) => None,
    }
}

fn resolve_one(field: &SettingField, value: SettingValue, home: &str, game_dir: &str) -> Resolved {
    match (field.kind, value) {
        (SettingKind::Bool, SettingValue::Bool(on)) => Resolved::Bool(on),
        (SettingKind::Path { .. }, SettingValue::Text(text)) => {
            Resolved::Path(expand_path(&text, home, game_dir))
        }
        (SettingKind::Choice { .. }, SettingValue::Text(text)) => Resolved::Choice(text),
        (_, SettingValue::Text(text)) => Resolved::Text(text),
        (_, SettingValue::Bool(on)) => Resolved::Bool(on),
    }
}
