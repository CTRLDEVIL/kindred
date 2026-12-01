use std::path::Path;

use crate::profile::GameProfile;
use thiserror::Error;

use crate::install::{Ledger, OLD_LOADER_DLL_SUFFIX, dll_origin, sha256_file};
use crate::plain_error::{ErrorCause, PlainError, plain_error, plain_error_with_cause};

#[derive(Debug, Error)]
pub enum InstallError {
    #[error("{0}")]
    Io(#[from] std::io::Error),
    #[error(
        "a file with the loader name in the game folder is not one this launcher installed; move it away first"
    )]
    ForeignFileInTheWay,
    #[error("the loader name is one of the game's own files; refusing to touch it")]
    LoaderIsAGameFile,
    #[error("the copied file does not match the source")]
    CopyMismatch,
}

impl InstallError {
    /// The error in words a player can act on; `what` is what the launcher tried, as "install the mod".
    pub fn plain(&self, what: &str) -> PlainError {
        match self {
            Self::Io(error) => plain_error(what, error),
            Self::CopyMismatch => {
                plain_error_with_cause(what, ErrorCause::BadDownload, &self.to_string())
            }
            Self::ForeignFileInTheWay | Self::LoaderIsAGameFile => {
                PlainError::plain(self.to_string())
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallOutcome {
    Installed,
    AlreadyCurrent,
    Updated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModStatus {
    NotInstalled,
    Current,
    Outdated,
    Foreign,
}

pub fn mod_status(
    profile: &dyn GameProfile,
    game_dir: &Path,
    source_dll: Option<&Path>,
    ledger: &Ledger,
) -> ModStatus {
    let target = game_dir.join(profile.loader_dll_name());
    if !target.is_file() || profile.is_game_exe(profile.loader_dll_name()) {
        return ModStatus::NotInstalled;
    }
    let Ok(installed_hash) = sha256_file(&target) else {
        return ModStatus::Foreign;
    };
    let source_hash = source_dll.and_then(|path| sha256_file(path).ok());
    if source_hash.as_deref() == Some(installed_hash.as_str()) {
        ModStatus::Current
    } else if ledger.contains(&installed_hash) || dll_origin(profile, &target).is_ours() {
        ModStatus::Outdated
    } else {
        ModStatus::Foreign
    }
}

pub fn install_dll(
    profile: &dyn GameProfile,
    game_dir: &Path,
    source_dll: &Path,
    ledger: &Ledger,
) -> Result<InstallOutcome, InstallError> {
    if profile.is_game_exe(profile.loader_dll_name()) {
        return Err(InstallError::LoaderIsAGameFile);
    }
    let target = game_dir.join(profile.loader_dll_name());
    let source_hash = sha256_file(source_dll)?;
    let existed = target.is_file();
    if existed {
        let installed_hash = sha256_file(&target)?;
        if installed_hash == source_hash {
            ledger.record(&source_hash)?;
            return Ok(InstallOutcome::AlreadyCurrent);
        }
        if !ledger.contains(&installed_hash) && !dll_origin(profile, &target).is_ours() {
            return Err(InstallError::ForeignFileInTheWay);
        }
        let mut backup = target.as_os_str().to_owned();
        backup.push(OLD_LOADER_DLL_SUFFIX);
        std::fs::copy(&target, backup)?;
    }
    std::fs::copy(source_dll, &target)?;
    if sha256_file(&target)? != source_hash {
        return Err(InstallError::CopyMismatch);
    }
    ledger.record(&source_hash)?;
    Ok(if existed {
        InstallOutcome::Updated
    } else {
        InstallOutcome::Installed
    })
}

pub fn uninstall_dll(
    profile: &dyn GameProfile,
    game_dir: &Path,
    ledger: &Ledger,
) -> Result<bool, InstallError> {
    if profile.is_game_exe(profile.loader_dll_name()) {
        return Err(InstallError::LoaderIsAGameFile);
    }
    let target = game_dir.join(profile.loader_dll_name());
    if !target.is_file() {
        return Ok(false);
    }
    if !ledger.contains(&sha256_file(&target)?) && !dll_origin(profile, &target).is_ours() {
        return Err(InstallError::ForeignFileInTheWay);
    }
    std::fs::remove_file(&target)?;
    Ok(true)
}
