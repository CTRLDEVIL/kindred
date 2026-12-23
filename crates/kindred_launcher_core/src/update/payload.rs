use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::install::exe_names_running;
use crate::profile::GameProfile;
use crate::update::{
    AvailableUpdate, GameHook, OwnBuild, PAYLOAD_STAGED_SUFFIX, UpdateError, UpdatePlan,
    download_verified, is_own_newer, restore_hook_dll, swap_in_hook_dll, verify_file,
};

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    use sha2::{Digest, Sha256};

    use crate::update::{FileKind, GameHook, Manifest, ManifestFile, UpdatePlan};

    use super::{AvailableUpdate, PayloadTarget, ensure_missing_hooks_with, hooks_to_install};

    static TEST_DIR_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "kindred_payload_test_{label}_{}_{}",
            std::process::id(),
            TEST_DIR_COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir creates");
        dir
    }

    fn sha256_hex(bytes: &[u8]) -> String {
        Sha256::digest(bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }

    fn manifest_file(name: &str, kind: FileKind, game: Option<&str>, bytes: &[u8]) -> ManifestFile {
        ManifestFile {
            name: name.to_owned(),
            kind,
            game: game.map(str::to_owned),
            platform: "windows".to_owned(),
            size: bytes.len() as u64,
            sha256: sha256_hex(bytes),
        }
    }

    fn sample_update(hooks: Vec<GameHook>) -> AvailableUpdate {
        let launcher = manifest_file("launcher.exe", FileKind::Launcher, None, b"launcher");
        AvailableUpdate {
            manifest: Manifest {
                channel: "release".to_owned(),
                commit: "bbbbbbb".to_owned(),
                commit_time: 0,
                built_at: 0,
                version: Some("u1".to_owned()),
                changes_schema: 0,
                changes: Vec::new(),
                changelog: None,
                files: Vec::new(),
            },
            plan: UpdatePlan {
                launcher,
                hooks,
                game_files: Vec::new(),
            },
            base_url: "http://127.0.0.1:0/".to_owned(),
            user_agent: "kindred-test".to_owned(),
        }
    }

    fn target_for(game_id: &str, display_name: &str) -> PayloadTarget {
        PayloadTarget {
            game_id: game_id.to_owned(),
            display_name: display_name.to_owned(),
            dir: PathBuf::from("/unused"),
            file_names: Vec::new(),
            dir_prefixes: Vec::new(),
            running_exe_names: Vec::new(),
        }
    }

    #[test]
    fn hooks_to_install_picks_missing_and_mismatched_hooks_for_matching_targets() {
        let dir = temp_dir("hooks_select");
        let missing = b"missing hook";
        let current = b"current hook";
        let stale = b"expected hook";
        let other = b"other hook";
        std::fs::write(dir.join("current.dll"), current).expect("current hook writes");
        std::fs::write(dir.join("stale.dll"), b"old bytes").expect("stale hook writes");
        let update = sample_update(vec![
            GameHook {
                game_id: "game-a".to_owned(),
                file: manifest_file("u1/missing.dll", FileKind::Hook, Some("game-a"), missing),
            },
            GameHook {
                game_id: "game-b".to_owned(),
                file: manifest_file("current.dll", FileKind::Hook, Some("game-b"), current),
            },
            GameHook {
                game_id: "game-c".to_owned(),
                file: manifest_file("stale.dll", FileKind::Hook, Some("game-c"), stale),
            },
            GameHook {
                game_id: "game-other".to_owned(),
                file: manifest_file("other.dll", FileKind::Hook, Some("game-other"), other),
            },
        ]);
        let targets = vec![
            target_for("game-a", "Game A"),
            target_for("game-b", "Game B"),
            target_for("game-c", "Game C"),
        ];
        let selected: Vec<&str> = hooks_to_install(&update, &dir, &targets, false)
            .into_iter()
            .map(|(hook, _)| hook.file.local_name())
            .collect();
        assert_eq!(selected, vec!["missing.dll", "stale.dll"]);
        let missing_only: Vec<&str> = hooks_to_install(&update, &dir, &targets, true)
            .into_iter()
            .map(|(hook, _)| hook.file.local_name())
            .collect();
        assert_eq!(missing_only, vec!["missing.dll"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn ensure_missing_hooks_skips_running_targets_and_current_hooks() {
        let dir = temp_dir("hooks_skip");
        let current = b"current hook";
        let missing = b"missing hook";
        std::fs::write(dir.join("current.dll"), current).expect("current hook writes");
        let update = sample_update(vec![
            GameHook {
                game_id: "game-current".to_owned(),
                file: manifest_file("current.dll", FileKind::Hook, Some("game-current"), current),
            },
            GameHook {
                game_id: "game-running".to_owned(),
                file: manifest_file("running.dll", FileKind::Hook, Some("game-running"), missing),
            },
        ]);
        let targets = vec![
            target_for("game-current", "Current Game"),
            target_for("game-running", "Running Game"),
        ];
        let lines = ensure_missing_hooks_with(
            &update,
            &dir,
            &targets,
            &|target| target.game_id == "game-running",
            false,
        )
        .expect("running target is skipped without network access");
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert!(lines[0].contains("skipped running.dll"), "{lines:?}");
        assert!(!dir.join("running.dll").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

const EXE_SUFFIX: &str = ".exe";
static STAGED_FILE_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PayloadTarget {
    pub game_id: String,
    pub display_name: String,
    pub dir: PathBuf,
    pub file_names: Vec<String>,
    pub dir_prefixes: Vec<String>,
    pub running_exe_names: Vec<String>,
}

#[derive(Debug, Default)]
pub struct StagedPayload {
    pending: Vec<(PathBuf, PathBuf)>,
    lines: Vec<String>,
}

#[derive(Debug, Default)]
pub struct SwappedPayload {
    swapped: Vec<(PathBuf, Option<PathBuf>)>,
    lines: Vec<String>,
}

impl PayloadTarget {
    pub fn for_profile(
        profile: &dyn GameProfile,
        launcher_dir: &Path,
        game_dir: Option<&Path>,
        work_dir: Option<&Path>,
    ) -> Option<Self> {
        let payload = profile.game_payload()?;
        let dir = payload.place.resolve(launcher_dir, game_dir, work_dir)?;
        let file_names: Vec<String> = payload
            .file_names
            .iter()
            .map(|name| (*name).to_owned())
            .collect();
        let dir_prefixes: Vec<String> = profile
            .game_payload_dirs()
            .iter()
            .filter_map(|prefix| normalize_dir_prefix(prefix))
            .collect();
        let mut running_exe_names: Vec<String> = profile
            .exe_names()
            .iter()
            .map(|name| (*name).to_owned())
            .collect();
        running_exe_names.extend(
            file_names
                .iter()
                .filter(|name| name.to_ascii_lowercase().ends_with(EXE_SUFFIX))
                .cloned(),
        );
        Some(Self {
            game_id: profile.game_id().to_owned(),
            display_name: profile.display_name().to_owned(),
            dir,
            file_names,
            dir_prefixes,
            running_exe_names,
        })
    }

    pub fn missing_files(&self) -> Vec<String> {
        self.file_names
            .iter()
            .filter(|name| !self.dir.join(name).is_file())
            .cloned()
            .collect()
    }

    pub fn is_complete(&self, plan: &UpdatePlan) -> bool {
        self.files_to_install(plan).is_empty()
    }

    pub fn expected_names(&self, plan: &UpdatePlan) -> Vec<String> {
        let mut names = self.file_names.clone();
        for file in plan.game_files_for(&self.game_id) {
            if self
                .dir_prefixes
                .iter()
                .any(|prefix| file.name.starts_with(prefix))
                && !names.iter().any(|existing| existing == &file.name)
            {
                names.push(file.name.clone());
            }
        }
        names
    }

    pub fn files_to_install(&self, plan: &UpdatePlan) -> Vec<String> {
        if !plan.has_game_files_for(&self.game_id) {
            return Vec::new();
        }
        self.expected_names(plan)
            .into_iter()
            .filter(|name| !self.file_matches_manifest(plan, name))
            .collect()
    }

    pub fn missing_payload_files(&self, plan: &UpdatePlan) -> Vec<String> {
        if !plan.has_game_files_for(&self.game_id) {
            return Vec::new();
        }
        self.expected_names(plan)
            .into_iter()
            .filter(|name| !self.dir.join(name).is_file())
            .collect()
    }

    fn file_matches_manifest(&self, plan: &UpdatePlan, name: &str) -> bool {
        let path = self.dir.join(name);
        let Some(expected) = plan.game_file(&self.game_id, name) else {
            return path.is_file();
        };
        verify_file(&path, expected).is_ok()
    }
}

impl StagedPayload {
    pub fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }

    pub fn swap_in(self) -> Result<SwappedPayload, UpdateError> {
        let mut swapped = SwappedPayload {
            swapped: Vec::new(),
            lines: self.lines,
        };
        let mut remaining = self.pending.into_iter();
        for (staged, destination) in remaining.by_ref() {
            match swap_in_hook_dll(&staged, &destination) {
                Ok(backup) => swapped.swapped.push((destination, backup)),
                Err(error) => {
                    let _ = std::fs::remove_file(&staged);
                    for (rest, _) in remaining {
                        let _ = std::fs::remove_file(rest);
                    }
                    swapped.undo();
                    return Err(error);
                }
            }
        }
        Ok(swapped)
    }

    pub fn discard(self) {
        for (staged, _) in self.pending {
            let _ = std::fs::remove_file(staged);
        }
    }
}

impl SwappedPayload {
    pub fn undo(self) {
        for (destination, backup) in self.swapped.into_iter().rev() {
            match backup {
                Some(backup) => restore_hook_dll(&backup, &destination),
                None => {
                    let _ = std::fs::remove_file(destination);
                }
            }
        }
    }

    pub fn commit(self) -> Vec<String> {
        for (_, backup) in self.swapped {
            if let Some(backup) = backup {
                let _ = std::fs::remove_file(backup);
            }
        }
        self.lines
    }
}

pub fn payload_running(target: &PayloadTarget) -> bool {
    let names: Vec<&str> = target
        .running_exe_names
        .iter()
        .map(String::as_str)
        .collect();
    exe_names_running(&names)
}

pub fn stage_game_payload(
    update: &AvailableUpdate,
    targets: &[PayloadTarget],
    is_running: &dyn Fn(&PayloadTarget) -> bool,
) -> Result<StagedPayload, UpdateError> {
    stage_game_payload_with(update, targets, is_running, false, false)
}

pub fn ensure_game_payload(
    update: &AvailableUpdate,
    targets: &[PayloadTarget],
    is_running: &dyn Fn(&PayloadTarget) -> bool,
) -> Result<Vec<String>, UpdateError> {
    ensure_game_payload_with(update, targets, is_running, false)
}

pub fn ensure_game_payload_for_build(
    update: &AvailableUpdate,
    own: &OwnBuild,
    targets: &[PayloadTarget],
    is_running: &dyn Fn(&PayloadTarget) -> bool,
) -> Result<Vec<String>, UpdateError> {
    ensure_game_payload_with(
        update,
        targets,
        is_running,
        is_own_newer(own, &update.manifest),
    )
}

fn ensure_game_payload_with(
    update: &AvailableUpdate,
    targets: &[PayloadTarget],
    is_running: &dyn Fn(&PayloadTarget) -> bool,
    only_missing: bool,
) -> Result<Vec<String>, UpdateError> {
    let mut lines = Vec::new();
    let mut needed: Vec<PayloadTarget> = Vec::new();
    for target in targets {
        let stale = if only_missing {
            target.missing_payload_files(&update.plan)
        } else {
            target.files_to_install(&update.plan)
        };
        if stale.is_empty() {
            if only_missing {
                lines.push(format!(
                    "keeping local game files for {}: this build is newer than {}",
                    target.display_name,
                    update.manifest.build_name()
                ));
            } else {
                lines.push(format!(
                    "the game files for {} already match {}",
                    target.display_name,
                    update.manifest.build_name()
                ));
            }
            continue;
        }
        lines.push(format!(
            "the game files for {} need {} ({})",
            target.display_name,
            update.manifest.build_name(),
            stale.join(", ")
        ));
        needed.push(target.clone());
    }
    if needed.is_empty() {
        return Ok(lines);
    }
    match install_game_payload_with(update, &needed, is_running, true, only_missing) {
        Ok(installed) => lines.extend(installed),
        Err(error)
            if needed.iter().all(|target| {
                if only_missing {
                    target.missing_payload_files(&update.plan).is_empty()
                } else {
                    target.is_complete(&update.plan)
                }
            }) =>
        {
            lines.push(format!(
                "another launcher put the game files in place first ({error})"
            ));
        }
        Err(error) => return Err(error),
    }
    Ok(lines)
}

pub fn install_game_payload(
    update: &AvailableUpdate,
    targets: &[PayloadTarget],
    is_running: &dyn Fn(&PayloadTarget) -> bool,
) -> Result<Vec<String>, UpdateError> {
    install_game_payload_with(update, targets, is_running, false, false)
}

fn stage_game_payload_with(
    update: &AvailableUpdate,
    targets: &[PayloadTarget],
    is_running: &dyn Fn(&PayloadTarget) -> bool,
    only_stale: bool,
    only_missing: bool,
) -> Result<StagedPayload, UpdateError> {
    let mut staged = StagedPayload::default();
    for target in targets {
        if let Err(error) = stage_one_target(
            update,
            target,
            is_running,
            &mut staged,
            only_stale,
            only_missing,
        ) {
            staged.discard();
            return Err(error);
        }
    }
    Ok(staged)
}

fn install_game_payload_with(
    update: &AvailableUpdate,
    targets: &[PayloadTarget],
    is_running: &dyn Fn(&PayloadTarget) -> bool,
    only_stale: bool,
    only_missing: bool,
) -> Result<Vec<String>, UpdateError> {
    let staged = stage_game_payload_with(update, targets, is_running, only_stale, only_missing)?;
    if let Some(target) = targets.iter().find(|target| is_running(target)) {
        staged.discard();
        return Err(UpdateError::GameRunning(target.display_name.clone()));
    }
    Ok(staged.swap_in()?.commit())
}

fn stage_one_target(
    update: &AvailableUpdate,
    target: &PayloadTarget,
    is_running: &dyn Fn(&PayloadTarget) -> bool,
    staged: &mut StagedPayload,
    only_stale: bool,
    only_missing: bool,
) -> Result<(), UpdateError> {
    if !update.plan.has_game_files_for(&target.game_id) {
        staged.lines.push(format!(
            "this build has no game files for {}; they were left as they are",
            target.display_name
        ));
        return Ok(());
    }
    if is_running(target) {
        return Err(UpdateError::GameRunning(target.display_name.clone()));
    }
    for name in &target.file_names {
        if update.plan.game_file(&target.game_id, name).is_none() {
            return Err(UpdateError::MissingFile(format!(
                "{name} for {}",
                target.display_name
            )));
        }
    }
    std::fs::create_dir_all(&target.dir)?;
    for name in target.expected_names(&update.plan) {
        let file = update
            .plan
            .game_file(&target.game_id, &name)
            .ok_or_else(|| {
                UpdateError::MissingFile(format!("{name} for {}", target.display_name))
            })?;
        let destination = target.dir.join(&name);
        if only_missing && destination.is_file() {
            continue;
        }
        if only_stale && verify_file(&destination, file).is_ok() {
            continue;
        }
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let staged_path = staged_path_of(&destination);
        download_verified(
            &update.file_url(&file.name),
            file,
            &staged_path,
            &update.user_agent,
        )?;
        staged.pending.push((staged_path, destination));
        staged.lines.push(format!(
            "downloaded and verified {name} for {}",
            target.display_name
        ));
    }
    Ok(())
}

fn normalize_dir_prefix(prefix: &str) -> Option<String> {
    let normalized = prefix.trim().replace('\\', "/");
    let trimmed = normalized.trim_matches('/');
    (!trimmed.is_empty()).then(|| format!("{trimmed}/"))
}

pub fn ensure_missing_hooks(
    update: &AvailableUpdate,
    launcher_dir: &Path,
    targets: &[PayloadTarget],
) -> Result<Vec<String>, UpdateError> {
    ensure_missing_hooks_with(update, launcher_dir, targets, &payload_running, false)
}

pub fn ensure_missing_hooks_for_build(
    update: &AvailableUpdate,
    own: &OwnBuild,
    launcher_dir: &Path,
    targets: &[PayloadTarget],
) -> Result<Vec<String>, UpdateError> {
    ensure_missing_hooks_with(
        update,
        launcher_dir,
        targets,
        &payload_running,
        is_own_newer(own, &update.manifest),
    )
}

fn ensure_missing_hooks_with(
    update: &AvailableUpdate,
    launcher_dir: &Path,
    targets: &[PayloadTarget],
    is_running: &dyn Fn(&PayloadTarget) -> bool,
    only_missing: bool,
) -> Result<Vec<String>, UpdateError> {
    let mut lines = Vec::new();
    for (hook, target) in hooks_to_install(update, launcher_dir, targets, only_missing) {
        let file_name = hook.file.local_name();
        if hook_target_running(targets, &hook.game_id, is_running) {
            lines.push(format!(
                "skipped {file_name} for {}: the game is running",
                target.display_name
            ));
            continue;
        }
        let destination = launcher_dir.join(file_name);
        let staged_path = staged_path_of(&destination);
        std::fs::create_dir_all(launcher_dir)?;
        download_verified(
            &update.file_url(&hook.file.name),
            &hook.file,
            &staged_path,
            &update.user_agent,
        )?;
        if hook_target_running(targets, &hook.game_id, is_running) {
            let _ = std::fs::remove_file(&staged_path);
            lines.push(format!(
                "skipped {file_name} for {}: the game started during the download",
                target.display_name
            ));
            continue;
        }
        match swap_in_hook_dll(&staged_path, &destination) {
            Ok(backup) => {
                if let Some(backup) = backup {
                    let _ = std::fs::remove_file(backup);
                }
                lines.push(format!(
                    "downloaded and verified {file_name} for {}",
                    target.display_name
                ));
            }
            Err(error) => {
                let _ = std::fs::remove_file(&staged_path);
                if verify_file(&destination, &hook.file).is_ok() {
                    lines.push(format!(
                        "another launcher put {file_name} in place first ({error})"
                    ));
                } else {
                    return Err(error);
                }
            }
        }
    }
    Ok(lines)
}

fn hooks_to_install<'a>(
    update: &'a AvailableUpdate,
    launcher_dir: &Path,
    targets: &'a [PayloadTarget],
    only_missing: bool,
) -> Vec<(&'a GameHook, &'a PayloadTarget)> {
    update
        .plan
        .hooks
        .iter()
        .filter_map(|hook| {
            let target = targets
                .iter()
                .find(|target| target.game_id == hook.game_id)?;
            let destination = launcher_dir.join(hook.file.local_name());
            let needs_install = if only_missing {
                !destination.is_file()
            } else {
                verify_file(&destination, &hook.file).is_err()
            };
            needs_install.then_some((hook, target))
        })
        .collect()
}

fn hook_target_running(
    targets: &[PayloadTarget],
    game_id: &str,
    is_running: &dyn Fn(&PayloadTarget) -> bool,
) -> bool {
    targets
        .iter()
        .filter(|target| target.game_id == game_id)
        .any(is_running)
}

fn staged_path_of(destination: &Path) -> PathBuf {
    let mut name = destination.as_os_str().to_owned();
    name.push(format!(
        ".{}-{}",
        std::process::id(),
        STAGED_FILE_COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    name.push(PAYLOAD_STAGED_SUFFIX);
    PathBuf::from(name)
}
