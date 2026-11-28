use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::setup::{MAX_SIGNATURE_BYTES, SetupError};
use crate::update::{
    MANIFEST_SIGNATURE_SUFFIX, MAX_MANIFEST_BYTES, ManifestFile, UpdateSource, base_url_of,
    download_verified, http_get, verify_file,
};

pub trait ReleaseSource {
    fn manifest(&self) -> Result<Vec<u8>, SetupError>;
    fn signature(&self) -> Result<Vec<u8>, SetupError>;
    fn download(&self, file: &ManifestFile, destination: &Path) -> Result<(), SetupError>;
}

#[derive(Clone, Debug)]
pub struct HttpReleaseSource {
    source: UpdateSource,
    user_agent: String,
    resolved_manifest_url: OnceLock<String>,
}

#[derive(Clone, Debug)]
pub struct DirReleaseSource {
    dir: PathBuf,
}

impl HttpReleaseSource {
    pub fn new(manifest_url: &str, user_agent: &str) -> Self {
        Self::from_source(UpdateSource::parse(manifest_url), user_agent)
    }

    pub fn from_source(source: UpdateSource, user_agent: &str) -> Self {
        Self {
            source,
            user_agent: user_agent.to_owned(),
            resolved_manifest_url: OnceLock::new(),
        }
    }

    fn manifest_url(&self) -> Result<&str, SetupError> {
        if let Some(url) = self.resolved_manifest_url.get() {
            return Ok(url);
        }
        let url = self
            .source
            .manifest_url(&self.user_agent)
            .map_err(release_error)?;
        Ok(self.resolved_manifest_url.get_or_init(|| url))
    }
}

impl ReleaseSource for HttpReleaseSource {
    fn manifest(&self) -> Result<Vec<u8>, SetupError> {
        http_get(self.manifest_url()?, MAX_MANIFEST_BYTES, &self.user_agent).map_err(release_error)
    }

    fn signature(&self) -> Result<Vec<u8>, SetupError> {
        let url = format!("{}{MANIFEST_SIGNATURE_SUFFIX}", self.manifest_url()?);
        http_get(&url, MAX_SIGNATURE_BYTES, &self.user_agent).map_err(release_error)
    }

    fn download(&self, file: &ManifestFile, destination: &Path) -> Result<(), SetupError> {
        let url = format!("{}{}", base_url_of(self.manifest_url()?), file.name);
        download_verified(&url, file, destination, &self.user_agent).map_err(release_error)
    }
}

impl DirReleaseSource {
    pub fn new(dir: &Path) -> Self {
        Self {
            dir: dir.to_owned(),
        }
    }

    fn read(&self, name: &str) -> Result<Vec<u8>, SetupError> {
        let path = self.dir.join(name);
        std::fs::read(&path).map_err(|error| SetupError::io(&path, &error))
    }
}

impl ReleaseSource for DirReleaseSource {
    fn manifest(&self) -> Result<Vec<u8>, SetupError> {
        self.read("manifest.json")
    }

    fn signature(&self) -> Result<Vec<u8>, SetupError> {
        self.read(&format!("manifest.json{MANIFEST_SIGNATURE_SUFFIX}"))
    }

    fn download(&self, file: &ManifestFile, destination: &Path) -> Result<(), SetupError> {
        let source = self.dir.join(&file.name);
        std::fs::copy(&source, destination).map_err(|error| SetupError::io(&source, &error))?;
        verify_file(destination, file).map_err(|error| {
            let _ = std::fs::remove_file(destination);
            release_error(error)
        })
    }
}

pub(crate) fn release_error(error: impl std::fmt::Display) -> SetupError {
    SetupError::Release(error.to_string())
}
