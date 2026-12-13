use std::path::Path;
use std::sync::atomic::AtomicBool;

use crate::download::{
    FailureKind, FileJob, TransferEnd, TransferEvent, TransferSettings,
    transfer_file_unless_cancelled,
};
use crate::prerequisites::state::{record_path, state_dir};
use crate::prerequisites::{
    ArchiveMember, Payload, Prerequisite, PrerequisiteError, Status, status,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InstallOutcome {
    AlreadyInstalled,
    Installed,
}

pub fn install(
    prerequisite: &Prerequisite,
    base_dir: &Path,
    user_agent: &str,
    on_progress: &mut dyn FnMut(u64),
) -> Result<InstallOutcome, PrerequisiteError> {
    install_unless_cancelled(
        prerequisite,
        base_dir,
        user_agent,
        &AtomicBool::new(false),
        on_progress,
    )
}

pub fn install_unless_cancelled(
    prerequisite: &Prerequisite,
    base_dir: &Path,
    user_agent: &str,
    cancel: &AtomicBool,
    on_progress: &mut dyn FnMut(u64),
) -> Result<InstallOutcome, PrerequisiteError> {
    prerequisite.validate()?;
    if status(prerequisite, base_dir) == Status::Installed {
        return Ok(InstallOutcome::AlreadyInstalled);
    }
    let io_error = |error: std::io::Error| {
        PrerequisiteError::Io(base_dir.display().to_string(), error.to_string())
    };
    std::fs::create_dir_all(state_dir(base_dir)).map_err(io_error)?;
    let artifact = &prerequisite.artifact;
    let downloaded = state_dir(base_dir).join(&prerequisite.id);
    let job = FileJob {
        name: prerequisite.id.clone(),
        url: artifact.url.clone(),
        destination: downloaded.clone(),
        size: artifact.size,
        sha256: Some(artifact.sha256.clone()),
    };
    let end = transfer_file_unless_cancelled(
        &job,
        &TransferSettings::new(user_agent),
        cancel,
        &mut |event| {
            if let TransferEvent::Bytes(done) = event {
                on_progress(done);
            }
        },
    )
    .map_err(|failure| match failure.kind {
        FailureKind::Damaged => PrerequisiteError::HashMismatch(prerequisite.id.clone()),
        FailureKind::Write => {
            PrerequisiteError::Io(downloaded.display().to_string(), failure.plain.detail)
        }
        FailureKind::Other => {
            PrerequisiteError::Network(prerequisite.id.clone(), failure.plain.detail)
        }
    })?;
    if end != TransferEnd::Done {
        return Err(PrerequisiteError::Cancelled(prerequisite.id.clone()));
    }
    let placed = place(prerequisite, base_dir, &downloaded);
    let _ = std::fs::remove_file(&downloaded);
    placed.map(|()| InstallOutcome::Installed)
}

pub fn install_from_file(
    prerequisite: &Prerequisite,
    base_dir: &Path,
    downloaded: &Path,
) -> Result<InstallOutcome, PrerequisiteError> {
    prerequisite.validate()?;
    if status(prerequisite, base_dir) == Status::Installed {
        return Ok(InstallOutcome::AlreadyInstalled);
    }
    let actual = crate::install::sha256_file(downloaded).map_err(|error| {
        PrerequisiteError::Io(downloaded.display().to_string(), error.to_string())
    })?;
    if !actual.eq_ignore_ascii_case(&prerequisite.artifact.sha256) {
        return Err(PrerequisiteError::HashMismatch(prerequisite.id.clone()));
    }
    place(prerequisite, base_dir, downloaded)?;
    Ok(InstallOutcome::Installed)
}

fn place(
    prerequisite: &Prerequisite,
    base_dir: &Path,
    downloaded: &Path,
) -> Result<(), PrerequisiteError> {
    match &prerequisite.artifact.payload {
        Payload::File { destination } => {
            let target = base_dir.join(destination);
            prepare_parent(&target)?;
            std::fs::copy(downloaded, &target)
                .map(|_| ())
                .map_err(|error| io_failure(&target, &error))?;
        }
        Payload::Archive { members } => {
            extract_members(&prerequisite.id, downloaded, members, base_dir)?
        }
    }
    std::fs::create_dir_all(state_dir(base_dir))
        .and_then(|()| {
            std::fs::write(
                record_path(prerequisite, base_dir),
                prerequisite.artifact.pinned_sha256(),
            )
        })
        .map_err(|error| io_failure(&state_dir(base_dir), &error))
}

fn extract_members(
    id: &str,
    archive_path: &Path,
    members: &[ArchiveMember],
    base_dir: &Path,
) -> Result<(), PrerequisiteError> {
    let file =
        std::fs::File::open(archive_path).map_err(|error| io_failure(archive_path, &error))?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|error| PrerequisiteError::BadArchive(id.to_string(), error.to_string()))?;
    for member in members {
        let mut entry = archive.by_name(&member.name_in_archive).map_err(|_| {
            PrerequisiteError::MissingMember {
                archive: id.to_string(),
                member: member.name_in_archive.clone(),
            }
        })?;
        let target = base_dir.join(&member.destination);
        prepare_parent(&target)?;
        let staging = target.with_extension("kindred_part");
        std::fs::File::create(&staging)
            .and_then(|mut out| std::io::copy(&mut entry, &mut out))
            .and_then(|_| std::fs::rename(&staging, &target))
            .map_err(|error| io_failure(&target, &error))?;
    }
    Ok(())
}

fn prepare_parent(target: &Path) -> Result<(), PrerequisiteError> {
    match target.parent() {
        Some(parent) => std::fs::create_dir_all(parent).map_err(|error| io_failure(parent, &error)),
        None => Ok(()),
    }
}

fn io_failure(path: &Path, error: &std::io::Error) -> PrerequisiteError {
    PrerequisiteError::Io(path.display().to_string(), error.to_string())
}
