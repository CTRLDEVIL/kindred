use sha2::{Digest, Sha256};

use crate::prerequisites::Prerequisite;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpectedFile {
    pub path: String,
    pub size: u64,
    pub sha256: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifySpec {
    pub id: String,
    pub title: String,
    pub version: String,
    pub files: Vec<ExpectedFile>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrerequisitesSpec {
    pub id: String,
    pub title: String,
    pub prerequisites: Vec<Prerequisite>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseSpec {
    pub id: String,
    pub title: String,
    pub manifest_url: String,
    pub public_key_hex: String,
    pub platform: String,
    pub install_dir: String,
    pub unpack_zip_binaries: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandSpec {
    pub id: String,
    pub title: String,
    pub program: String,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    pub done_marker: Option<String>,
    pub wrapper: CommandWrapper,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CommandWrapper {
    #[default]
    None,
    Inherit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SetupStep {
    VerifyGameFiles(VerifySpec),
    FetchPrerequisites(PrerequisitesSpec),
    InstallRelease(ReleaseSpec),
    RunCommand(CommandSpec),
}

impl SetupStep {
    pub fn id(&self) -> &str {
        match self {
            Self::VerifyGameFiles(spec) => &spec.id,
            Self::FetchPrerequisites(spec) => &spec.id,
            Self::InstallRelease(spec) => &spec.id,
            Self::RunCommand(spec) => &spec.id,
        }
    }

    pub fn title(&self) -> &str {
        match self {
            Self::VerifyGameFiles(spec) => &spec.title,
            Self::FetchPrerequisites(spec) => &spec.title,
            Self::InstallRelease(spec) => &spec.title,
            Self::RunCommand(spec) => &spec.title,
        }
    }

    pub fn fingerprint(&self) -> String {
        Sha256::digest(format!("{self:?}").as_bytes())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }
}
