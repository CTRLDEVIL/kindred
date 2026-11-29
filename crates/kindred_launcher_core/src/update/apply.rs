use std::path::{Path, PathBuf};

use crate::profile::GameProfile;

use crate::update::{
    AvailableUpdate, OLD_HOOK_DLL_SUFFIX, PayloadTarget, STAGING_DIR_NAME, UpdateError,
    download_verified, stage_game_payload,
};

pub fn apply_update(
    update: &AvailableUpdate,
    current_exe: &Path,
    games: &[&'static dyn GameProfile],
) -> Result<(), UpdateError> {
    apply_update_with_payload(update, current_exe, games, &[], &|_| false).map(|_| ())
}

pub fn apply_hook_update(
    update: &AvailableUpdate,
    current_exe: &Path,
    games: &[&'static dyn GameProfile],
) -> Result<(), UpdateError> {
    apply_hook_update_with_payload(update, current_exe, games, &[], &|_| false).map(|_| ())
}

pub fn apply_update_with_payload(
    update: &AvailableUpdate,
    current_exe: &Path,
    games: &[&'static dyn GameProfile],
    payload: &[PayloadTarget],
    is_running: &dyn Fn(&PayloadTarget) -> bool,
) -> Result<Vec<String>, UpdateError> {
    in_staging(current_exe, |exe_dir, staging| {
        replace_from_staging(update, exe_dir, staging, games, payload, is_running, true)
    })
}

pub fn apply_hook_update_with_payload(
    update: &AvailableUpdate,
    current_exe: &Path,
    games: &[&'static dyn GameProfile],
    payload: &[PayloadTarget],
    is_running: &dyn Fn(&PayloadTarget) -> bool,
) -> Result<Vec<String>, UpdateError> {
    in_staging(current_exe, |exe_dir, staging| {
        replace_from_staging(update, exe_dir, staging, games, payload, is_running, false)
    })
}

pub fn swap_in_hook_dll(staged: &Path, destination: &Path) -> Result<Option<PathBuf>, UpdateError> {
    let backup = (destination.is_file()).then(|| old_path_of(destination));
    if let Some(backup) = &backup {
        std::fs::rename(destination, backup)?;
    }
    if let Err(error) = std::fs::rename(staged, destination) {
        if let Some(backup) = &backup {
            let _ = std::fs::rename(backup, destination);
        }
        return Err(error.into());
    }
    Ok(backup)
}

pub fn restore_hook_dll(backup: &Path, destination: &Path) {
    let _ = std::fs::remove_file(destination);
    let _ = std::fs::rename(backup, destination);
}

fn in_staging(
    current_exe: &Path,
    work: impl FnOnce(&Path, &Path) -> Result<Vec<String>, UpdateError>,
) -> Result<Vec<String>, UpdateError> {
    let exe_dir = current_exe
        .parent()
        .ok_or_else(|| UpdateError::Io("the launcher has no folder".to_owned()))?;
    let staging = exe_dir.join(STAGING_DIR_NAME);
    let _ = std::fs::remove_dir_all(&staging);
    std::fs::create_dir_all(&staging)?;
    let result = work(exe_dir, &staging);
    let _ = std::fs::remove_dir_all(&staging);
    result
}

fn replace_from_staging(
    update: &AvailableUpdate,
    exe_dir: &Path,
    staging: &Path,
    games: &[&'static dyn GameProfile],
    payload: &[PayloadTarget],
    is_running: &dyn Fn(&PayloadTarget) -> bool,
    replace_launcher: bool,
) -> Result<Vec<String>, UpdateError> {
    let staged_hooks = download_hooks(update, staging, games)?;
    let staged_payload = stage_game_payload(update, payload, is_running)?;
    if staged_hooks.is_empty() && staged_payload.is_empty() {
        return Err(UpdateError::MissingFile(
            "hook dll or game files for a game this launcher knows".to_owned(),
        ));
    }
    let staged_launcher = staging.join(update.plan.launcher.local_name());
    if replace_launcher {
        let downloaded = download_verified(
            &update.file_url(&update.plan.launcher.name),
            &update.plan.launcher,
            &staged_launcher,
            &update.user_agent,
        )
        .and_then(|()| make_executable(&staged_launcher));
        if let Err(error) = downloaded {
            staged_payload.discard();
            return Err(error);
        }
    }
    if let Some(target) = payload.iter().find(|target| is_running(target))
        && !staged_payload.is_empty()
    {
        staged_payload.discard();
        return Err(UpdateError::GameRunning(target.display_name.clone()));
    }
    let swapped_hooks = match swap_in_hooks(&staged_hooks, exe_dir) {
        Ok(swapped) => swapped,
        Err(error) => {
            staged_payload.discard();
            return Err(error);
        }
    };
    let swapped_payload = match staged_payload.swap_in() {
        Ok(swapped) => swapped,
        Err(error) => {
            undo_swaps(&swapped_hooks);
            return Err(error);
        }
    };
    if replace_launcher && let Err(error) = self_replace::self_replace(&staged_launcher) {
        swapped_payload.undo();
        undo_swaps(&swapped_hooks);
        return Err(UpdateError::Io(error.to_string()));
    }
    let mut lines = Vec::new();
    if !staged_hooks.is_empty() {
        lines.push("downloaded and verified the new hook dll".to_owned());
    }
    lines.extend(swapped_payload.commit());
    drop_backups(swapped_hooks);
    Ok(lines)
}

fn download_hooks(
    update: &AvailableUpdate,
    staging: &Path,
    games: &[&'static dyn GameProfile],
) -> Result<Vec<(&'static str, PathBuf)>, UpdateError> {
    let mut staged = Vec::new();
    for hook in &update.plan.hooks {
        let Some(profile) = games.iter().find(|game| game.game_id() == hook.game_id) else {
            continue;
        };
        let staged_path = staging.join(hook.file.local_name());
        download_verified(
            &update.file_url(&hook.file.name),
            &hook.file,
            &staged_path,
            &update.user_agent,
        )?;
        staged.push((profile.hook_dll_name(), staged_path));
    }
    Ok(staged)
}

fn swap_in_hooks(
    staged: &[(&'static str, PathBuf)],
    exe_dir: &Path,
) -> Result<Vec<(PathBuf, Option<PathBuf>)>, UpdateError> {
    let mut swapped: Vec<(PathBuf, Option<PathBuf>)> = Vec::new();
    for (dll_name, staged_path) in staged {
        let destination = exe_dir.join(dll_name);
        match swap_in_hook_dll(staged_path, &destination) {
            Ok(backup) => swapped.push((destination, backup)),
            Err(error) => {
                undo_swaps(&swapped);
                return Err(error);
            }
        }
    }
    Ok(swapped)
}

fn undo_swaps(swapped: &[(PathBuf, Option<PathBuf>)]) {
    for (destination, backup) in swapped {
        match backup {
            Some(backup) => restore_hook_dll(backup, destination),
            None => {
                let _ = std::fs::remove_file(destination);
            }
        }
    }
}

fn drop_backups(swapped: Vec<(PathBuf, Option<PathBuf>)>) {
    for (_, backup) in swapped {
        if let Some(backup) = backup {
            let _ = std::fs::remove_file(backup);
        }
    }
}

fn old_path_of(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(OLD_HOOK_DLL_SUFFIX);
    PathBuf::from(name)
}

#[cfg(unix)]
fn make_executable(path: &Path) -> Result<(), UpdateError> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))?;
    Ok(())
}

#[cfg(not(unix))]
fn make_executable(_path: &Path) -> Result<(), UpdateError> {
    Ok(())
}
