use kindred_launcher_core::GameProfile;
use kindred_launcher_core::install::ModStatus;

use crate::home::GameCard;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExeGuard {
    Clear,
    GameChanged,
    GameChangedUpdateKnown(String),
}

/// Warnings a game's home row can show under its facts, each a sentence naming the app. `play_without_coop` is
/// set when co-op is off because the game changed, so the row offers to start the game alone instead.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CardNotes {
    pub exe_guard_note: Option<String>,
    pub foreign_loader_note: Option<String>,
    pub other_mod_files_note: Option<String>,
    pub play_without_coop: bool,
}

pub fn exe_guard(exe_identity_known: bool, update_build: Option<&str>) -> ExeGuard {
    match (exe_identity_known, update_build) {
        (true, _) => ExeGuard::Clear,
        (false, None) => ExeGuard::GameChanged,
        (false, Some(build)) => ExeGuard::GameChangedUpdateKnown(build.to_owned()),
    }
}

impl ExeGuard {
    pub fn blocks_coop(&self) -> bool {
        *self != Self::Clear
    }

    pub fn note(&self, app_name: &str) -> Option<String> {
        let next_step = match self {
            Self::Clear => return None,
            Self::GameChanged => "Check for a launcher update.".to_owned(),
            Self::GameChangedUpdateKnown(build) => {
                format!("A newer build is ready ({build}): update, then try again.")
            }
        };
        Some(format!(
            "The game has changed since this {app_name} build was made, usually after a game update. Co-op is off until {app_name} supports it. {next_step}"
        ))
    }
}

/// The notes for a game's home row. `server_build` is the short commit of a build the update server offers.
pub fn card_notes<G: GameProfile + 'static>(
    card: &GameCard<G>,
    server_build: Option<&str>,
    app_name: &str,
) -> CardNotes {
    let found = card.install.as_ref().is_some_and(|game| game.exe_present());
    let guard = exe_guard(card.exe_supported, server_build);
    let guarded = found && card.profile.supports_install() && guard.blocks_coop();
    CardNotes {
        exe_guard_note: guard.note(app_name).filter(|_| guarded),
        foreign_loader_note: foreign_loader_note(card, app_name),
        other_mod_files_note: other_mod_files_note(card, app_name),
        play_without_coop: guarded,
    }
}

fn foreign_loader_note<G: GameProfile + 'static>(
    card: &GameCard<G>,
    app_name: &str,
) -> Option<String> {
    (card.profile.supports_install() && card.mod_status == ModStatus::Foreign).then(|| {
        format!(
            "Another mod's file has the name {app_name} needs ({}), so the mod is not installed. Move that file out of the game folder to use {app_name}.",
            card.profile.loader_dll_name()
        )
    })
}

fn other_mod_files_note<G: GameProfile + 'static>(
    card: &GameCard<G>,
    app_name: &str,
) -> Option<String> {
    // A foreign file at our loader's name already has its own note.
    let names: Vec<&str> = card
        .other_mod_files
        .iter()
        .map(String::as_str)
        .filter(|name| {
            card.mod_status != ModStatus::Foreign
                || !name.eq_ignore_ascii_case(card.profile.loader_dll_name())
        })
        .collect();
    (card.profile.supports_install() && !names.is_empty()).then(|| {
        format!(
            "Another mod's file is in the game folder: {}. Mods that load the same way can stop {app_name} working.",
            names.join(", ")
        )
    })
}
