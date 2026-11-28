use std::path::Path;

use kindred_launcher_core::GameProfile;
use kindred_launcher_core::install::{ModStatus, loader_dll_origin};
use kindred_launcher_core::prerequisites::Requirement;
use kindred_launcher_core::self_check::{
    CheckSection, SelfCheckReport, add_build_section, add_launch_section,
};
use kindred_launcher_core::steam::GameInstall;

use crate::game_setup::StepState;
use crate::launcher::{Launcher, Session};
use crate::prerequisites::ItemStatus;
use crate::saved::{SavedConfig, main_config_path};
use crate::setup::LauncherConfig;

const FINGERPRINT_SHOWN_CHARS: usize = 16;

impl<S: Session> Launcher<S> {
    pub fn self_check(&self) -> SelfCheckReport {
        let mut report = SelfCheckReport::default();
        let name = self.profile.display_name();
        let section = report.section(format!("{name}: files"));
        self.add_file_lines(section);
        if let Some(game) = &self.game {
            let section = report.section(format!("{name}: launch"));
            add_launch_section(section, game, &self.settings);
        }
        let section = report.section(format!("{name}: setup"));
        self.add_setup_lines(section);
        report
    }

    fn add_file_lines(&self, section: &mut CheckSection) {
        let Some(game) = &self.game else {
            section.line("game folder", "not found", false);
            return;
        };
        section.line("game folder", game.game_dir.display().to_string(), true);
        let exe = game.exe_path();
        section.line("game exe", exe.display().to_string(), exe.is_file());
        self.add_mod_line(section, game);
        for entry in self.prerequisites.entries() {
            let ready = entry.status == ItemStatus::Verified;
            let required = entry.prerequisite.requirement == Requirement::Required;
            let text = match (&entry.status, required) {
                (ItemStatus::Verified, _) => "found".to_owned(),
                (_, true) => "missing".to_owned(),
                (_, false) => "missing, optional".to_owned(),
            };
            section.line(
                &format!("extra {}", entry.prerequisite.id),
                text,
                ready || !required,
            );
        }
    }

    fn add_mod_line(&self, section: &mut CheckSection, game: &GameInstall<S::Game>) {
        if !self.profile.supports_install() {
            return;
        }
        if let Some(origin) = loader_dll_origin(self.profile, &game.game_dir) {
            section.line(
                self.profile.loader_dll_name(),
                origin.describe(),
                origin.is_ours(),
            );
        }
        let installed = matches!(self.mod_status, ModStatus::Current | ModStatus::Outdated);
        let source = self.dll_source.as_deref().map(Path::display);
        match (installed, source) {
            (true, _) => section.line("mod dll", "installed", true),
            (false, Some(path)) => {
                section.line("mod dll", format!("ready to install: {path}"), true)
            }
            (false, None) => section.line("mod dll", "not installed and not found", false),
        }
    }

    fn add_setup_lines(&self, section: &mut CheckSection) {
        let steps = self.game_setup.steps();
        for (row, step) in self.game_setup.rows().iter().zip(steps) {
            let (text, ok) = match &row.state {
                StepState::Done => ("done".to_owned(), true),
                StepState::Running => ("running".to_owned(), false),
                StepState::Waiting => ("waiting".to_owned(), false),
                StepState::Failed(error) => (format!("failed: {error}"), false),
            };
            let fingerprint: String = step
                .fingerprint()
                .chars()
                .take(FINGERPRINT_SHOWN_CHARS)
                .collect();
            section.line(
                &row.title,
                format!("{text} (fingerprint {fingerprint})"),
                ok,
            );
        }
    }
}

pub fn run_self_check<S: Session>(config: &LauncherConfig<S>) -> i32 {
    config.install();
    let saved = main_config_path()
        .map(|path| SavedConfig::load(&path))
        .unwrap_or_default();
    let mut launcher = Launcher::from_parts(config, saved, None);
    launcher.refresh();
    let mut report = SelfCheckReport::default();
    add_build_section(report.section("Launcher"), config.identity);
    for profile in S::games() {
        if !launcher.choose_game(profile) {
            continue;
        }
        report.sections.extend(launcher.self_check().sections);
    }
    print!("{}", report.render());
    report.exit_code()
}
