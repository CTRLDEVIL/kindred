use crate::cli::{Command, parse_command};
use crate::error::ReleaseError;
use crate::key::generate_key_file;
use crate::sign::sign_manifest_file;

pub fn run(arguments: &[String]) -> Result<String, ReleaseError> {
    match parse_command(arguments)? {
        Command::Keygen { out } => generate_key_file(&out),
        Command::Sign { key_file, manifest } => {
            let signature = sign_manifest_file(&key_file, &manifest)?;
            Ok(format!("wrote {}", signature.display()))
        }
    }
}
