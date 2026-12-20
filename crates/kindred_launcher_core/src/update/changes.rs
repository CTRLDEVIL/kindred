use serde::{Deserialize, Deserializer, Serialize};

use crate::update::{CHANGES_SCHEMA_VERSION, Manifest};

const HTTPS_PREFIX: &str = "https://";
const BULLET_PREFIXES: [&str; 3] = ["- ", "* ", "\u{2022} "];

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangelogItem {
    pub text: String,
    pub link: Option<String>,
    pub bullet: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangelogSection {
    pub heading: Option<String>,
    pub items: Vec<ChangelogItem>,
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

    pub fn changelog_sections(&self) -> Vec<ChangelogSection> {
        changelog_sections(self.whats_new(), self.changelog.as_deref())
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

pub fn lenient_changelog<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<String>, D::Error> {
    let text = match Option::deserialize(deserializer)? {
        Some(serde_json::Value::String(text)) => text,
        Some(serde_json::Value::Array(values)) => values
            .into_iter()
            .filter_map(|value| match value {
                serde_json::Value::String(line) => Some(line),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n"),
        _ => return Ok(None),
    };
    let trimmed = text.trim();
    Ok((!trimmed.is_empty()).then(|| trimmed.to_owned()))
}

pub fn parse_changelog_text(text: &str) -> Vec<ChangelogSection> {
    let mut sections: Vec<ChangelogSection> = Vec::new();
    for raw_line in text.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(heading) = strip_heading(trimmed) {
            sections.push(ChangelogSection {
                heading: Some(heading),
                items: Vec::new(),
            });
            continue;
        }
        let (bullet, body) = strip_bullet(trimmed);
        let cleaned = collapse_whitespace(body);
        if cleaned.is_empty() {
            continue;
        }
        if sections.is_empty() {
            sections.push(ChangelogSection {
                heading: None,
                items: Vec::new(),
            });
        }
        if let Some(section) = sections.last_mut() {
            section.items.push(ChangelogItem {
                text: cleaned,
                link: None,
                bullet,
            });
        }
    }
    sections.retain(|section| !section.items.is_empty());
    sections
}

pub fn changelog_sections(
    changes: &[ChangeEntry],
    changelog: Option<&str>,
) -> Vec<ChangelogSection> {
    if let Some(text) = changelog {
        let parsed = parse_changelog_text(text);
        if !parsed.is_empty() {
            return parsed;
        }
    }
    ChangeKind::IN_ORDER
        .into_iter()
        .filter_map(|kind| {
            let items: Vec<ChangelogItem> = changes
                .iter()
                .filter(|entry| entry.kind == kind)
                .map(|entry| ChangelogItem {
                    text: entry.text.clone(),
                    link: entry.link.clone(),
                    bullet: true,
                })
                .collect();
            (!items.is_empty()).then(|| ChangelogSection {
                heading: Some(kind.heading().to_owned()),
                items,
            })
        })
        .collect()
}

pub fn release_notes_text(version: Option<&str>, changes: &[ChangeEntry]) -> String {
    release_notes_for_sections(version, &changelog_sections(changes, None))
}

pub fn release_notes_for_sections(version: Option<&str>, sections: &[ChangelogSection]) -> String {
    let mut text = match version.map(str::trim).filter(|version| !version.is_empty()) {
        Some(version) => format!("## What's new in {version}\n"),
        None => "## What's new\n".to_owned(),
    };
    if sections.is_empty() {
        text.push_str("\nNo listed changes.\n");
        return text;
    }
    for section in sections {
        match &section.heading {
            Some(heading) => text.push_str(&format!("\n### {heading}\n\n")),
            None => text.push('\n'),
        }
        for item in &section.items {
            let prefix = if item.bullet { "- " } else { "" };
            match &item.link {
                Some(link) => {
                    text.push_str(&format!("{prefix}{} ([details]({link}))\n", item.text))
                }
                None => text.push_str(&format!("{prefix}{}\n", item.text)),
            }
        }
    }
    text
}

fn clean_entry(mut entry: ChangeEntry) -> Option<ChangeEntry> {
    entry.text = collapse_whitespace(&entry.text);
    if entry.text.is_empty() {
        return None;
    }
    entry.link = entry
        .link
        .map(|link| link.trim().to_owned())
        .filter(|link| link.starts_with(HTTPS_PREFIX) && !link.contains(char::is_whitespace));
    Some(entry)
}

fn collapse_whitespace(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn strip_heading(line: &str) -> Option<String> {
    if !line.starts_with('#') {
        return None;
    }
    let heading = collapse_whitespace(line.trim_start_matches('#'));
    (!heading.is_empty()).then_some(heading)
}

fn strip_bullet(line: &str) -> (bool, &str) {
    for prefix in BULLET_PREFIXES {
        if let Some(rest) = line.strip_prefix(prefix) {
            return (true, rest);
        }
    }
    (false, line)
}
