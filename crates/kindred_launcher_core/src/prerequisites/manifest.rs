use std::path::{Component, Path};

use crate::prerequisites::PrerequisiteError;

const SHA256_HEX_LENGTH: usize = 64;
const LOOPBACK_HTTP_PREFIXES: [&str; 2] = ["http://127.0.0.1:", "http://[::1]:"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Requirement {
    Required,
    OptIn,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArchiveMember {
    pub name_in_archive: String,
    pub destination: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Payload {
    File { destination: String },
    Archive { members: Vec<ArchiveMember> },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Artifact {
    pub url: String,
    pub sha256: String,
    pub size: Option<u64>,
    pub payload: Payload,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prerequisite {
    pub id: String,
    pub title: String,
    pub licence_notice: String,
    pub requirement: Requirement,
    pub artifact: Artifact,
}

impl Prerequisite {
    pub fn validate(&self) -> Result<(), PrerequisiteError> {
        let bad = |why: &str| PrerequisiteError::BadManifest(self.id.clone(), why.to_string());
        let id_is_plain = !self.id.is_empty()
            && self
                .id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.');
        if !id_is_plain || self.id.starts_with('.') {
            return Err(bad("the id must be letters, digits, '-', '_' or '.'"));
        }
        if self.artifact.sha256.len() != SHA256_HEX_LENGTH
            || !self.artifact.sha256.chars().all(|c| c.is_ascii_hexdigit())
        {
            return Err(bad("the pinned SHA-256 is not 64 hex digits"));
        }
        if !is_https_or_loopback(&self.artifact.url) {
            return Err(bad("the url must be https"));
        }
        let destinations = self.artifact.destinations();
        if destinations.is_empty() {
            return Err(bad("nothing to place"));
        }
        for destination in destinations {
            if !is_safe_relative(destination) {
                return Err(bad("a destination escapes the base directory"));
            }
        }
        Ok(())
    }
}

impl Artifact {
    pub fn destinations(&self) -> Vec<&str> {
        match &self.payload {
            Payload::File { destination } => vec![destination.as_str()],
            Payload::Archive { members } => members
                .iter()
                .map(|member| member.destination.as_str())
                .collect(),
        }
    }

    pub fn pinned_sha256(&self) -> String {
        self.sha256.to_ascii_lowercase()
    }
}

pub(crate) fn is_https_or_loopback(url: &str) -> bool {
    url.starts_with("https://")
        || LOOPBACK_HTTP_PREFIXES
            .iter()
            .any(|prefix| url.starts_with(prefix))
}

pub(crate) fn is_safe_relative(path: &str) -> bool {
    !path.is_empty()
        && Path::new(path)
            .components()
            .all(|component| matches!(component, Component::Normal(_)))
}
