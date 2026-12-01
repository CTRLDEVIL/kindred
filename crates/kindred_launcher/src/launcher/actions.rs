use std::path::PathBuf;

use kindred_launcher_core::GameProfile;
use kindred_launcher_core::install::{
    InstallOutcome, LEDGER_FILE_NAME, Ledger, dll_origin, install_dll, uninstall_dll,
};
use kindred_launcher_core::plain_error::PlainError;
use kindred_launcher_core::settings::Settings;
use kindred_launcher_core::steam::GameInstall;

use crate::launcher::FailureLines;
use crate::launcher::payload::{PayloadFetch, ensure_payload_blocking};
use crate::platform::{add_override, fetch_dll_from_ci, remove_override};
use crate::saved::cache_dir;

#[derive(Debug, Clone, Default)]
pub struct ActionReport {
    pub lines: Vec<String>,
    pub details: Vec<(usize, String)>,
    pub failed: bool,
    pub fetched_dll: Option<PathBuf>,
}

impl ActionReport {
    fn line(&mut self, text: impl Into<String>) {
        self.lines.push(text.into());
    }

    fn fail(&mut self, text: impl Into<String>) {
        self.lines.push(text.into());
        self.failed = true;
    }

    fn fail_plain(&mut self, plain: PlainError) {
        self.details.push((self.lines.len(), plain.detail));
        self.lines.push(plain.player);
        self.failed = true;
    }

    pub fn into_failure_lines(self) -> FailureLines {
        FailureLines {
            lines: self.lines,
            details: self.details,
        }
    }
}

pub fn ledger_path() -> Option<PathBuf> {
    cache_dir().map(|dir| dir.join(LEDGER_FILE_NAME))
}

pub fn run_install<P: GameProfile + 'static>(
    game: GameInstall<P>,
    settings: &Settings,
    dll_source: Option<PathBuf>,
) -> ActionReport {
    run_install_with_payload(game, settings, dll_source, None)
}

pub fn run_install_with_payload<P: GameProfile + 'static>(
    game: GameInstall<P>,
    settings: &Settings,
    dll_source: Option<PathBuf>,
    fetch: Option<PayloadFetch>,
) -> ActionReport {
    let mut report = ActionReport::default();
    let Some(ledger_file) = ledger_path() else {
        report.fail("no cache folder on this system");
        return report;
    };
    let source = match dll_source {
        Some(path) => path,
        None if game.profile.game_payload().is_some() => {
            return finish_payload_install(game, settings, report, fetch);
        }
        None if !cfg!(debug_assertions) => {
            report.fail(format!(
                "{} was not found next to the launcher",
                game.profile.hook_dll_name()
            ));
            return report;
        }
        None => match cache_dir()
            .ok_or_else(|| "no cache folder".to_owned())
            .and_then(|dir| fetch_dll_from_ci(game.profile, &dir))
        {
            Ok(path) => {
                report.line(format!(
                    "downloaded the newest CI build to {}",
                    path.display()
                ));
                report.fetched_dll = Some(path.clone());
                path
            }
            Err(error) => {
                let what = format!(
                    "get {}, which is not next to the launcher",
                    game.profile.hook_dll_name()
                );
                report.fail_plain(PlainError::from_text(&what, &error));
                return report;
            }
        },
    };
    match install_dll(
        game.profile,
        &game.game_dir,
        &source,
        &Ledger::new(&ledger_file),
    ) {
        Ok(InstallOutcome::Installed) => report.line("installed the mod"),
        Ok(InstallOutcome::Updated) => report.line("updated the mod"),
        Ok(InstallOutcome::AlreadyCurrent) => {
            report.line("the mod is already installed and current")
        }
        Err(error) => {
            report.fail_plain(error.plain("install the mod"));
            return report;
        }
    }
    match add_override(&game, settings) {
        Ok(true) => report.line("added the Proton DLL override"),
        Ok(false) => {}
        Err(error) => report.fail_plain(error.plain("add the Proton DLL override")),
    }
    report
}

fn finish_payload_install<P: GameProfile + 'static>(
    game: GameInstall<P>,
    settings: &Settings,
    mut report: ActionReport,
    fetch: Option<PayloadFetch>,
) -> ActionReport {
    if let Some(fetch) = fetch {
        match ensure_payload_blocking(&fetch) {
            Ok(lines) => report.lines.extend(lines),
            Err(error) => {
                report.fail(format!("could not install the game files: {error}"));
                return report;
            }
        }
    }
    let loader = game.game_dir.join(game.profile.loader_dll_name());
    if !dll_origin(game.profile, &loader).is_ours() {
        report.fail(format!(
            "the build server has not delivered {} to the game folder yet",
            game.profile.loader_dll_name()
        ));
        return report;
    }
    report.line("the game files from the build server are in the game folder");
    match add_override(&game, settings) {
        Ok(true) => report.line("added the Proton DLL override"),
        Ok(false) => {}
        Err(error) => report.fail_plain(error.plain("add the Proton DLL override")),
    }
    report
}

pub fn run_uninstall<P: GameProfile + 'static>(
    game: GameInstall<P>,
    settings: &Settings,
) -> ActionReport {
    let mut report = ActionReport::default();
    let Some(ledger_file) = ledger_path() else {
        report.fail("no cache folder on this system");
        return report;
    };
    match uninstall_dll(game.profile, &game.game_dir, &Ledger::new(&ledger_file)) {
        Ok(true) => report.line("removed the mod DLL"),
        Ok(false) => report.line("the mod DLL was not installed"),
        Err(error) => {
            report.fail_plain(error.plain("remove the mod"));
            return report;
        }
    }
    match remove_override(&game, settings) {
        Ok(true) => report.line("removed the Proton DLL override"),
        Ok(false) => {}
        Err(error) => report.fail_plain(error.plain("remove the Proton DLL override")),
    }
    report
}
