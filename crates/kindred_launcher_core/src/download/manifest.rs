use std::collections::HashSet;
use std::time::Duration;

use serde::Deserialize;

use crate::download::{MANIFEST_VERSION, PART_RECORD_SUFFIX, PART_SUFFIX};
use crate::plain_error::{PlainError, plain_error};
use crate::prerequisites::{is_https_or_loopback, is_safe_relative};

const SHA256_HEX_LENGTH: usize = 64;
const MANIFEST_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Manifest {
    pub files: Vec<ManifestFile>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManifestFile {
    pub path: String,
    pub url: String,
    pub size: Option<u64>,
    pub sha256: Option<String>,
}

#[derive(Deserialize)]
struct VersionOnly {
    version: u32,
}

#[derive(Deserialize)]
struct RawManifest {
    files: Vec<RawFile>,
}

#[derive(Deserialize)]
struct RawFile {
    path: String,
    url: Option<String>,
    size: Option<u64>,
    sha256: Option<String>,
}

pub fn fetch_manifest(url: &str, user_agent: &str) -> Result<Manifest, PlainError> {
    let what = "fetch the download list";
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .user_agent(user_agent)
        .timeout_global(Some(MANIFEST_TIMEOUT))
        .build()
        .into();
    let text = agent
        .get(url)
        .call()
        .and_then(|response| response.into_body().read_to_string())
        .map_err(|error| plain_error(what, &error))?;
    parse_manifest(&text, url)
}

pub fn parse_manifest(text: &str, manifest_url: &str) -> Result<Manifest, PlainError> {
    let unreadable =
        |why: String| PlainError::plain(format!("The download list is not valid: {why}"));
    let version = serde_json::from_str::<VersionOnly>(text)
        .map_err(|error| unreadable(error.to_string()))?
        .version;
    if version != MANIFEST_VERSION {
        return Err(PlainError::plain(format!(
            "The download list is version {version}, which this launcher does not understand. Update the launcher."
        )));
    }
    let raw: RawManifest =
        serde_json::from_str(text).map_err(|error| unreadable(error.to_string()))?;
    let mut seen = HashSet::new();
    let mut files = Vec::with_capacity(raw.files.len());
    for file in raw.files {
        if !is_plain_relative_path(&file.path) {
            return Err(unreadable(format!(
                "{} is not a plain path inside the download folder",
                file.path
            )));
        }
        if !seen.insert(file.path.to_lowercase()) {
            return Err(unreadable(format!("{} is listed twice", file.path)));
        }
        if let Some(sha256) = &file.sha256
            && (sha256.len() != SHA256_HEX_LENGTH || !sha256.chars().all(|c| c.is_ascii_hexdigit()))
        {
            return Err(unreadable(format!(
                "the SHA-256 of {} is not 64 hex digits",
                file.path
            )));
        }
        let url = resolve_url(manifest_url, file.url.as_deref().unwrap_or(&file.path));
        if !is_https_or_loopback(&url) {
            return Err(unreadable(format!(
                "the address of {} is not https",
                file.path
            )));
        }
        files.push(ManifestFile {
            path: file.path,
            url,
            size: file.size,
            sha256: file.sha256.map(|sha256| sha256.to_ascii_lowercase()),
        });
    }
    Ok(Manifest { files })
}

fn is_plain_relative_path(path: &str) -> bool {
    // Paths are written with '/', so a backslash or a drive colon only ever means a Windows escape.
    let lowered = path.to_lowercase();
    !path.contains(['\\', ':'])
        && path
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
        && !lowered.ends_with(PART_SUFFIX)
        && !lowered.ends_with(PART_RECORD_SUFFIX)
        && is_safe_relative(path)
}

fn is_absolute_url(reference: &str) -> bool {
    reference.split_once("://").is_some_and(|(scheme, _)| {
        !scheme.is_empty()
            && scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
    })
}

fn resolve_url(manifest_url: &str, reference: &str) -> String {
    if is_absolute_url(reference) {
        return reference.to_string();
    }
    let without_query = manifest_url
        .split(['?', '#'])
        .next()
        .unwrap_or(manifest_url);
    let scheme_end = without_query.find("://").map_or(0, |at| at + 3);
    if let Some(absolute_path) = reference.strip_prefix('/') {
        let origin_end = without_query[scheme_end..]
            .find('/')
            .map_or(without_query.len(), |at| scheme_end + at);
        return format!("{}/{absolute_path}", &without_query[..origin_end]);
    }
    let directory_end = without_query[scheme_end..]
        .rfind('/')
        .map_or(without_query.len(), |at| scheme_end + at);
    format!("{}/{reference}", &without_query[..directory_end])
}
