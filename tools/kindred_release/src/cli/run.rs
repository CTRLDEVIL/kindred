use std::path::Path;

use kindred_launcher_core::update::{parse_manifest, release_notes_for_sections};

use crate::cli::{Command, parse_command};
use crate::error::ReleaseError;
use crate::key::generate_key_file;
use crate::manifest::write_manifest;
use crate::sign::sign_manifest_file;

pub fn run(arguments: &[String]) -> Result<String, ReleaseError> {
    match parse_command(arguments)? {
        Command::Keygen { out } => generate_key_file(&out),
        Command::Sign { key_file, manifest } => {
            let signature = sign_manifest_file(&key_file, &manifest)?;
            Ok(format!("wrote {}", signature.display()))
        }
        Command::Notes { manifest } => release_notes(&manifest),
        Command::Manifest(request) => {
            let written = write_manifest(&request)?;
            Ok(format!("wrote {}", written.display()))
        }
        Command::Help { text } => Ok(text.to_owned()),
    }
}

fn release_notes(manifest: &Path) -> Result<String, ReleaseError> {
    let bytes = std::fs::read(manifest).map_err(|source| ReleaseError::Io {
        path: manifest.to_owned(),
        source,
    })?;
    let parsed =
        parse_manifest(&bytes).map_err(|error| ReleaseError::BadManifest(error.to_string()))?;
    Ok(
        release_notes_for_sections(parsed.version.as_deref(), &parsed.changelog_sections())
            .trim_end()
            .to_owned(),
    )
}
