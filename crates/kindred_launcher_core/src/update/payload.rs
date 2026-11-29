use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::install::exe_names_running;
use crate::profile::GameProfile;
use crate::update::{
    AvailableUpdate, PAYLOAD_STAGED_SUFFIX, UpdateError, UpdatePlan, download_verified,
    restore_hook_dll, swap_in_hook_dll, verify_file,
};

const EXE_SUFFIX: &str = ".exe";
static STAGED_FILE_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PayloadTarget {
    pub game_id: String,
    pub display_name: String,
    pub dir: PathBuf,
    pub file_names: Vec<String>,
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

    pub fn files_to_install(&self, plan: &UpdatePlan) -> Vec<String> {
        if !plan.has_game_files_for(&self.game_id) {
            return Vec::new();
        }
        self.file_names
            .iter()
            .filter(|name| !self.file_matches_manifest(plan, name))
            .cloned()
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
    let mut staged = StagedPayload::default();
    for target in targets {
        if let Err(error) = stage_one_target(update, target, is_running, &mut staged) {
            staged.discard();
            return Err(error);
        }
    }
    Ok(staged)
}

pub fn ensure_game_payload(
    update: &AvailableUpdate,
    targets: &[PayloadTarget],
    is_running: &dyn Fn(&PayloadTarget) -> bool,
) -> Result<Vec<String>, UpdateError> {
    let mut lines = Vec::new();
    let mut needed: Vec<PayloadTarget> = Vec::new();
    for target in targets {
        let stale = target.files_to_install(&update.plan);
        if stale.is_empty() {
            lines.push(format!(
                "the game files for {} already match {}",
                target.display_name,
                update.manifest.build_name()
            ));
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
    match install_game_payload(update, &needed, is_running) {
        Ok(installed) => lines.extend(installed),
        Err(error) if needed.iter().all(|target| target.is_complete(&update.plan)) => {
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
    let staged = stage_game_payload(update, targets, is_running)?;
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
    std::fs::create_dir_all(&target.dir)?;
    for name in &target.file_names {
        let file = update
            .plan
            .game_file(&target.game_id, name)
            .ok_or_else(|| {
                UpdateError::MissingFile(format!("{name} for {}", target.display_name))
            })?;
        let destination = target.dir.join(name);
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
