use serde::{Deserialize, Deserializer, Serialize};

use crate::update::{CHANGES_SCHEMA_VERSION, Manifest};

const HTTPS_PREFIX: &str = "https://";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeEntry {
    pub kind: ChangeKind,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChangeKind {
    Feature,
    Fix,
    Perf,
    #[serde(other)]
    Other,
}

impl ChangeKind {
    pub const fn heading(self) -> &'static str {
        match self {
            Self::Feature => "New",
            Self::Fix => "Fixed",
            Self::Perf => "Faster",
            Self::Other => "Other",
        }
    }

    pub const IN_ORDER: [Self; 4] = [Self::Feature, Self::Fix, Self::Perf, Self::Other];
}

impl Manifest {
    pub fn whats_new(&self) -> &[ChangeEntry] {
        if self.changes_schema > CHANGES_SCHEMA_VERSION {
            return &[];
        }
        &self.changes
    }
}

pub fn lenient_changes<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<ChangeEntry>, D::Error> {
    let values: Vec<serde_json::Value> = match Option::deserialize(deserializer)? {
        Some(serde_json::Value::Array(values)) => values,
        _ => return Ok(Vec::new()),
    };
    Ok(values
        .into_iter()
        .filter_map(|value| serde_json::from_value::<ChangeEntry>(value).ok())
        .filter_map(clean_entry)
        .collect())
}

pub fn release_notes_text(version: Option<&str>, changes: &[ChangeEntry]) -> String {
    let mut text = match version.map(str::trim).filter(|version| !version.is_empty()) {
        Some(version) => format!("## What's new in {version}\n"),
        None => "## What's new\n".to_owned(),
    };
    if changes.is_empty() {
        text.push_str("\nNo listed changes.\n");
        return text;
    }
    for kind in ChangeKind::IN_ORDER {
        let entries: Vec<&ChangeEntry> =
            changes.iter().filter(|entry| entry.kind == kind).collect();
        if entries.is_empty() {
            continue;
        }
        text.push_str(&format!("\n### {}\n\n", kind.heading()));
        for entry in entries {
            match &entry.link {
                Some(link) => text.push_str(&format!("- {} ([details]({link}))\n", entry.text)),
                None => text.push_str(&format!("- {}\n", entry.text)),
            }
        }
    }
    text
}

fn clean_entry(mut entry: ChangeEntry) -> Option<ChangeEntry> {
    entry.text = entry.text.split_whitespace().collect::<Vec<_>>().join(" ");
    if entry.text.is_empty() {
        return None;
    }
    entry.link = entry
        .link
        .map(|link| link.trim().to_owned())
        .filter(|link| link.starts_with(HTTPS_PREFIX) && !link.contains(char::is_whitespace));
    Some(entry)
}
