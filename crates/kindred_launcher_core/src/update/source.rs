use serde::Deserialize;

use crate::update::fetch::http_get;
use crate::update::{
    GITHUB_API_BASE, GITHUB_SOURCE_PREFIX, MAX_GITHUB_RELEASE_BYTES, RELEASE_MANIFEST_NAME,
    UpdateError,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateSource {
    ManifestUrl(String),
    GithubLatestRelease { api_base: String, repo: String },
}

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    #[serde(default)]
    assets: Vec<GithubAsset>,
}

#[derive(Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
}

impl UpdateSource {
    pub fn parse(text: &str) -> Self {
        let text = text.trim();
        match text.strip_prefix(GITHUB_SOURCE_PREFIX) {
            Some(repo) => Self::github(repo),
            None => Self::ManifestUrl(text.to_owned()),
        }
    }

    pub fn github(repo: &str) -> Self {
        Self::github_at(GITHUB_API_BASE, repo)
    }

    pub fn github_at(api_base: &str, repo: &str) -> Self {
        Self::GithubLatestRelease {
            api_base: api_base.trim_end_matches('/').to_owned(),
            repo: repo.trim().trim_matches('/').to_owned(),
        }
    }

    pub fn manifest_url(&self, user_agent: &str) -> Result<String, UpdateError> {
        match self {
            Self::ManifestUrl(url) => Ok(url.clone()),
            Self::GithubLatestRelease { api_base, repo } => {
                latest_release_manifest_url(api_base, repo, user_agent)
            }
        }
    }
}

pub fn is_github_source(text: &str) -> bool {
    text.trim().starts_with(GITHUB_SOURCE_PREFIX)
}

fn latest_release_manifest_url(
    api_base: &str,
    repo: &str,
    user_agent: &str,
) -> Result<String, UpdateError> {
    if !is_owner_and_name(repo) {
        return Err(UpdateError::BadManifest(format!(
            "{repo:?} is not an owner/name GitHub repository"
        )));
    }
    let url = format!("{api_base}/repos/{repo}/releases/latest");
    let bytes = http_get(&url, MAX_GITHUB_RELEASE_BYTES, user_agent)?;
    let release: GithubRelease = serde_json::from_slice(&bytes)
        .map_err(|error| UpdateError::BadManifest(format!("the GitHub release: {error}")))?;
    release
        .assets
        .into_iter()
        .find(|asset| asset.name == RELEASE_MANIFEST_NAME)
        .map(|asset| asset.browser_download_url)
        .ok_or_else(|| {
            UpdateError::MissingFile(format!(
                "{RELEASE_MANIFEST_NAME} in release {}",
                release.tag_name
            ))
        })
}

fn is_owner_and_name(repo: &str) -> bool {
    let mut parts = repo.split('/');
    let plain = |part: &str| {
        !part.is_empty()
            && part != "."
            && part != ".."
            && part
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || "-_.".contains(character))
    };
    matches!((parts.next(), parts.next(), parts.next()), (Some(owner), Some(name), None) if plain(owner) && plain(name))
}
