use thiserror::Error;

#[derive(Debug, Error)]
pub enum PrerequisiteError {
    #[error("{0} is not a valid prerequisite: {1}")]
    BadManifest(String, String),
    #[error("could not download {0}: {1}")]
    Network(String, String),
    #[error("{0} was cancelled")]
    Cancelled(String),
    #[error("{0} does not match its pinned hash or size")]
    HashMismatch(String),
    #[error("{archive} has no member {member}")]
    MissingMember { archive: String, member: String },
    #[error("{0} is not a readable archive: {1}")]
    BadArchive(String, String),
    #[error("could not write {0}: {1}")]
    Io(String, String),
}
