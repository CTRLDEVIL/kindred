use std::path::{Path, PathBuf};

use kindred_launcher_core::GameProfile;
use kindred_launcher_core::install::{
    Ledger, ModStatus, dll_next_to_executable, file_names_in, mod_status, newer_dll,
    newest_cached_ci_dll, proxy_dlls_in_the_way, sha256_file,
};
use kindred_launcher_core::setup::{SETUP_STATE_FILE_NAME, SetupState};
use kindred_launcher_core::steam::{GameInstall, detect_game};

use crate::saved::{SavedConfig, cache_dir, setup_work_dir};

const SHORT_BUILD_CHARS: usize = 8;

#[derive(Debug)]
pub struct GameCard<G: GameProfile + 'static> {
    pub profile: &'static G,
    pub install: Option<GameInstall<G>>,
    pub dll_source: Option<PathBuf>,
    pub mod_status: ModStatus,
    pub installed_build: Option<String>,
    pub ready_build: Option<String>,
    pub exe_supported: bool,
    pub needs_setup: bool,
    pub other_mod_files: Vec<String>,
}

impl<G: GameProfile + 'static> Clone for GameCard<G> {
    fn clone(&self) -> Self {
        Self {
            profile: self.profile,
            install: self.install.clone(),
            dll_source: self.dll_source.clone(),
            mod_status: self.mod_status,
            installed_build: self.installed_build.clone(),
            ready_build: self.ready_build.clone(),
            exe_supported: self.exe_supported,
            needs_setup: self.needs_setup,
            other_mod_files: self.other_mod_files.clone(),
        }
    }
}

impl<G: GameProfile + 'static> PartialEq for GameCard<G> {
    fn eq(&self, other: &Self) -> bool {
        self.profile.game_id() == other.profile.game_id()
            && self.install == other.install
            && self.dll_source == other.dll_source
            && self.mod_status == other.mod_status
            && self.installed_build == other.installed_build
            && self.ready_build == other.ready_build
            && self.exe_supported == other.exe_supported
            && self.needs_setup == other.needs_setup
            && self.other_mod_files == other.other_mod_files
    }
}

impl<G: GameProfile + 'static> Eq for GameCard<G> {}

pub fn build_card<G: GameProfile + 'static, S>(
    profile: &'static G,
    config: &SavedConfig<S>,
    ledger_file: Option<&Path>,
) -> GameCard<G> {
    let install = detect_game(profile, config.game_dir_for(profile).as_deref());
    let dll_source = dll_source_for(
        profile.game_payload().is_some(),
        dll_next_to_executable(profile),
        cache_dir().and_then(|dir| newest_cached_ci_dll(profile, &dir)),
    );
    let status = match (&install, ledger_file) {
        (Some(game), Some(ledger)) => mod_status(
            profile,
            &game.game_dir,
            dll_source.as_deref(),
            &Ledger::new(ledger),
        ),
        _ => ModStatus::NotInstalled,
    };
    let status = status_with_payload(
        status,
        profile.game_payload().is_some(),
        dll_source.is_some(),
    );
    let installed_build = install
        .as_ref()
        .filter(|_| matches!(status, ModStatus::Current | ModStatus::Outdated))
        .and_then(|game| sha256_file(&game.game_dir.join(profile.loader_dll_name())).ok())
        .map(|hash| hash.chars().take(SHORT_BUILD_CHARS).collect());
    let ready_build = dll_source
        .as_deref()
        .filter(|_| status == ModStatus::Outdated)
        .and_then(|dll| sha256_file(dll).ok())
        .map(|hash| hash.chars().take(SHORT_BUILD_CHARS).collect());
    let exe_supported = install
        .as_ref()
        .is_some_and(GameInstall::exe_build_supported);
    let needs_setup = needs_setup(profile, config, install.as_ref());
    let other_mod_files = install.as_ref().map_or_else(Vec::new, |game| {
        proxy_dlls_in_the_way(
            &file_names_in(&game.game_dir),
            profile.loader_dll_name(),
            status,
        )
    });
    GameCard {
        profile,
        install,
        dll_source,
        mod_status: status,
        installed_build,
        ready_build,
        exe_supported,
        needs_setup,
        other_mod_files,
    }
}

pub fn dll_source_for(
    has_payload: bool,
    sibling: Option<PathBuf>,
    cached_ci: Option<PathBuf>,
) -> Option<PathBuf> {
    if has_payload {
        return cached_ci;
    }
    newer_dll(sibling, cached_ci)
}

pub fn status_with_payload(
    status: ModStatus,
    has_payload: bool,
    has_sibling_dll: bool,
) -> ModStatus {
    if status == ModStatus::Outdated && has_payload && !has_sibling_dll {
        ModStatus::Current
    } else {
        status
    }
}

fn needs_setup<G: GameProfile + 'static, S>(
    profile: &'static G,
    config: &SavedConfig<S>,
    install: Option<&GameInstall<G>>,
) -> bool {
    let game_dir = install.map(|game| game.game_dir.as_path());
    let steps = profile.setup(&config.settings_for(profile, game_dir));
    let saved = match (install, setup_work_dir(profile.game_id())) {
        (Some(game), Some(work_dir)) => {
            SetupState::load(&work_dir.join(SETUP_STATE_FILE_NAME), &game.game_dir)
        }
        _ => SetupState::empty(Path::new("")),
    };
    saved.leaves_work(&steps)
}
