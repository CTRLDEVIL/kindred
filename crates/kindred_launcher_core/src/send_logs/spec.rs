use std::path::PathBuf;

use crate::send_logs::SEND_LOGS_ARGUMENT;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtraPath {
    pub folder: &'static str,
    pub pattern: PathBuf,
    pub newest: Option<usize>,
    pub recursive_pattern: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendLogsSpec {
    pub url: &'static str,
    pub key: Option<&'static str>,
    pub extra_paths: Vec<ExtraPath>,
}

impl ExtraPath {
    pub fn all_matching(folder: &'static str, pattern: PathBuf) -> Self {
        Self {
            folder,
            pattern,
            newest: None,
            recursive_pattern: None,
        }
    }

    pub fn newest_matching(folder: &'static str, pattern: PathBuf, count: usize) -> Self {
        Self {
            folder,
            pattern,
            newest: Some(count),
            recursive_pattern: None,
        }
    }

    pub fn recursive_matching(folder: &'static str, dir: PathBuf, pattern: &str) -> Self {
        Self {
            folder,
            pattern: dir,
            newest: None,
            recursive_pattern: Some(pattern.to_owned()),
        }
    }
}

impl SendLogsSpec {
    pub fn key_text(&self) -> Option<&'static str> {
        self.key.map(str::trim).filter(|key| !key.is_empty())
    }
}

pub fn send_logs_offered(dev_build: bool, spec: Option<&SendLogsSpec>) -> bool {
    dev_build && spec.is_some_and(|spec| !spec.url.trim().is_empty() && spec.key_text().is_some())
}

pub fn send_logs_requested(arguments: &[String], offered: bool) -> bool {
    offered
        && arguments
            .iter()
            .any(|argument| argument == SEND_LOGS_ARGUMENT)
}
