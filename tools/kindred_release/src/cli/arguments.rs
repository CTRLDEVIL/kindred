use std::path::PathBuf;

use crate::error::ReleaseError;
use crate::manifest::{MANIFEST_HELP, ManifestRequest, parse_manifest_request};

const HELP_FLAG: &str = "--help";
const USAGE: &str = "usage: kindred_release keygen --out <file> | sign --key-file <file> <manifest> | notes <manifest> | manifest --out <file> ... (see manifest --help)";

#[derive(Debug, Clone)]
pub enum Command {
    Keygen {
        out: PathBuf,
    },
    Sign {
        key_file: PathBuf,
        manifest: PathBuf,
    },
    Notes {
        manifest: PathBuf,
    },
    Manifest(ManifestRequest),
    Help {
        text: &'static str,
    },
}

pub fn parse_command(arguments: &[String]) -> Result<Command, ReleaseError> {
    let (name, rest) = arguments.split_first().ok_or_else(usage)?;
    if rest.iter().any(|argument| argument == HELP_FLAG) {
        return Ok(Command::Help {
            text: if name == "manifest" {
                MANIFEST_HELP
            } else {
                USAGE
            },
        });
    }
    let flags = Flags::split(rest)?;
    match name.as_str() {
        "keygen" => Ok(Command::Keygen {
            out: flags.one("--out")?.into(),
        }),
        "sign" => Ok(Command::Sign {
            key_file: flags.one("--key-file")?.into(),
            manifest: flags.positional()?.into(),
        }),
        "notes" => Ok(Command::Notes {
            manifest: flags.positional()?.into(),
        }),
        "manifest" => Ok(Command::Manifest(parse_manifest_request(
            flags.named(),
            flags.positional_list(),
        )?)),
        _ => Err(usage()),
    }
}

struct Flags {
    named: Vec<(String, String)>,
    positional: Vec<String>,
}

impl Flags {
    fn split(arguments: &[String]) -> Result<Self, ReleaseError> {
        let mut named = Vec::new();
        let mut positional = Vec::new();
        let mut iterator = arguments.iter();
        while let Some(argument) = iterator.next() {
            if argument.starts_with("--") {
                let value = iterator
                    .next()
                    .ok_or_else(|| ReleaseError::Usage(format!("{argument} needs a value")))?;
                named.push((argument.clone(), value.clone()));
            } else {
                positional.push(argument.clone());
            }
        }
        Ok(Self { named, positional })
    }

    fn one(&self, flag: &str) -> Result<String, ReleaseError> {
        self.named
            .iter()
            .find(|(name, _)| name == flag)
            .map(|(_, value)| value.clone())
            .ok_or_else(|| ReleaseError::Usage(format!("missing {flag}")))
    }

    fn named(&self) -> &[(String, String)] {
        &self.named
    }

    fn positional_list(&self) -> &[String] {
        &self.positional
    }

    fn positional(&self) -> Result<String, ReleaseError> {
        match self.positional.as_slice() {
            [only] => Ok(only.clone()),
            _ => Err(ReleaseError::Usage(
                "expected exactly one manifest path".to_owned(),
            )),
        }
    }
}

fn usage() -> ReleaseError {
    ReleaseError::Usage(USAGE.to_owned())
}
