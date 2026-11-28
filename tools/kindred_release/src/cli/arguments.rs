use std::path::PathBuf;

use crate::error::ReleaseError;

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
}

pub fn parse_command(arguments: &[String]) -> Result<Command, ReleaseError> {
    let (name, rest) = arguments.split_first().ok_or_else(usage)?;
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
    ReleaseError::Usage(
        "usage: kindred_release keygen --out <file> | sign --key-file <file> <manifest> | notes <manifest>".to_owned(),
    )
}
