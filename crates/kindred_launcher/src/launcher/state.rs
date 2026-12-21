use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::time::Instant;

use eframe::egui::Context;

use kindred_launcher_core::GameProfile;
use kindred_launcher_core::install::{ModStatus, open_url};
use kindred_launcher_core::logs::{LAUNCHER_LOG_BEFORE_ROLE, LogWriter};
use kindred_launcher_core::second_copy::LOGS_FOLDER_NAME;
use kindred_launcher_core::settings::{SettingValue, Settings};
use kindred_launcher_core::steam::GameInstall;

use crate::downloads::DownloadList;
use crate::game_setup::SetupFlow;
use crate::home::{BannerArtStore, GameCard, PortraitArtStore, build_card};
use crate::launcher::{
    ActionReport, DevArgs, DevLogUploader, FailureLog, GameSearch, LogUploader, Screen, SendLogs,
    Session, Updater, ledger_path, run_install_with_payload, run_uninstall,
};
use crate::lobby::LobbyState;
use crate::prerequisites::PrerequisiteStep;
use crate::saved::{SavedConfig, config_path, data_dir, logs_dir, process_config_home};
use crate::setup::{LauncherConfig, identity};
use crate::tasks::Task;
use crate::two_copies::TwoCopies;
use kindred_launcher_core::config::ConfigRole;

const MAX_LOG_LINES: usize = 5000;
pub const GAME_POLL_SECONDS: f64 = 2.0;
const STAMP_FORMAT: &str = "%Y%m%d-%H%M%S";

pub struct Launcher<S: Session> {
    pub config: SavedConfig<S::Settings>,
    pub profile: &'static S::Game,
    pub screen: Screen,
    pub cards: Vec<GameCard<S::Game>>,
    pub banner_art: BannerArtStore,
    pub portrait_art: PortraitArtStore,
    pub game_page_art: BannerArtStore,
    pub setup_page_art: BannerArtStore,
    pub game: Option<GameInstall<S::Game>>,
    pub settings: Settings,
    pub dll_source: Option<PathBuf>,
    pub mod_status: ModStatus,
    pub any_game_running: bool,
    pub game_seen_since: Option<Instant>,
    pub game_polled_at: f64,
    pub game_poll: Option<Receiver<bool>>,
    pub log: Vec<String>,
    pub failures: FailureLog,
    pub export_note: Option<String>,
    pub override_text: String,
    pub work: Option<Task<ActionReport>>,
    pub updater: Updater,
    pub log_uploader: LogUploader,
    pub dev_log_uploader: DevLogUploader,
    pub send_logs: SendLogs,
    pub log_writer: Option<LogWriter>,
    pub log_written: usize,
    pub two_copies: TwoCopies,
    pub dev: DevArgs,
    pub lobby: LobbyState,
    pub prerequisites: PrerequisiteStep,
    pub downloads: DownloadList,
    pub game_setup: SetupFlow,
    pub game_search: GameSearch,
    pub advanced_panel_open: bool,
    pub session: S,
}

impl<S: Session> Launcher<S> {
    pub fn load(app: &LauncherConfig<S>) -> Self {
        app.install();
        let config = config_path()
            .map(|path| SavedConfig::load(&path))
            .unwrap_or_default();
        let log_writer = logs_dir().and_then(|dir| {
            LogWriter::start(&dir, LAUNCHER_LOG_BEFORE_ROLE, identity().build_commit).ok()
        });
        let mut launcher = Self::from_parts(app, config, log_writer);
        launcher.log_config_home();
        launcher.refresh();
        launcher
    }

    pub fn from_parts(
        app: &LauncherConfig<S>,
        config: SavedConfig<S::Settings>,
        log_writer: Option<LogWriter>,
    ) -> Self {
        app.install();
        let launcher_started_at = std::time::SystemTime::now();
        let profile = S::default_game();
        let override_text = config
            .game_dir_for(profile)
            .map(|dir| dir.display().to_string())
            .unwrap_or_default();
        let settings = config.settings_for(profile, None);
        let session = (app.new_session)(&config);
        Self {
            config,
            profile,
            screen: Screen::Home,
            cards: Vec::new(),
            banner_art: BannerArtStore::default(),
            portrait_art: PortraitArtStore::default(),
            game_page_art: BannerArtStore::default(),
            setup_page_art: BannerArtStore::default(),
            game: None,
            settings,
            dll_source: None,
            mod_status: ModStatus::NotInstalled,
            any_game_running: false,
            game_seen_since: None,
            game_polled_at: f64::NEG_INFINITY,
            game_poll: None,
            log: Vec::new(),
            failures: FailureLog::default(),
            export_note: None,
            override_text,
            work: None,
            updater: Updater::default(),
            log_uploader: LogUploader::new(launcher_started_at),
            dev_log_uploader: DevLogUploader::new(launcher_started_at),
            send_logs: SendLogs::default(),
            log_writer,
            log_written: 0,
            two_copies: TwoCopies::default(),
            dev: DevArgs::default(),
            lobby: LobbyState::default(),
            prerequisites: PrerequisiteStep::default(),
            downloads: DownloadList::default(),
            game_setup: SetupFlow::default(),
            game_search: GameSearch::default(),
            advanced_panel_open: false,
            session,
        }
    }

    pub fn refresh(&mut self) {
        let ledger = ledger_path();
        self.cards = S::games()
            .iter()
            .map(|profile| build_card(*profile, &self.config, ledger.as_deref()))
            .collect();
        let active = self
            .cards
            .iter()
            .find(|card| card.profile.game_id() == self.profile.game_id())
            .cloned();
        self.game = active.as_ref().and_then(|card| card.install.clone());
        self.refresh_settings();
        self.dll_source = active.as_ref().and_then(|card| card.dll_source.clone());
        self.mod_status = active.map_or(ModStatus::NotInstalled, |card| card.mod_status);
        self.poll_game();
        self.refresh_prerequisites();
        self.refresh_setup();
        S::refresh(self);
    }

    pub fn refresh_settings(&mut self) {
        let game_dir = self.game.as_ref().map(|game| game.game_dir.as_path());
        self.settings = self.config.settings_for(self.profile, game_dir);
    }

    pub fn set_setting(&mut self, id: &str, value: SettingValue) {
        self.config.set_setting_for(self.profile, id, value);
        self.save_config();
        self.refresh_settings();
    }

    pub fn open_advanced_panel(&mut self) {
        self.advanced_panel_open = true;
    }

    pub fn close_advanced_panel(&mut self) {
        self.advanced_panel_open = false;
    }

    pub fn reset_advanced_settings(&mut self) {
        for field in self.profile.settings() {
            if field.advanced && field.id != kindred_launcher_core::settings::GAME_DIR_SETTING_ID {
                self.config.clear_setting_for(self.profile, field.id);
            }
        }
        self.save_config();
        self.refresh_settings();
    }

    pub fn tick(&mut self, now_seconds: f64, ctx: &Context) {
        if let Some(report) = self.work.as_ref().and_then(Task::try_take) {
            self.work = None;
            if let Some(path) = report.fetched_dll.clone() {
                self.dll_source = Some(path);
            }
            self.failures
                .record_lines(&mut self.log, report.into_failure_lines());
            self.refresh();
        }
        self.banner_art.load_new_cards(&self.cards, ctx);
        self.poll_game_when_due(now_seconds);
        self.tick_updates(ctx);
        self.tick_prerequisites();
        self.tick_downloads(ctx);
        self.tick_setup();
        self.tick_game_search();
        self.tick_log_upload(ctx);
        self.tick_send_logs(ctx);
        S::poll_background(self);
        self.step_two_copies(now_seconds);
        self.write_new_log_lines();
        self.tick_dev_log_upload(ctx);
        if self.log.len() > MAX_LOG_LINES {
            let dropped = self.log.len() - MAX_LOG_LINES;
            self.log.drain(..dropped);
            self.log_written = self.log_written.saturating_sub(dropped);
            self.failures.drop_old_details(dropped);
        }
        S::tick(self, now_seconds, ctx);
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(GAME_POLL_SECONDS));
    }

    fn log_config_home(&mut self) {
        let Some(home) = process_config_home() else {
            return;
        };
        match home.role {
            ConfigRole::Second => self.log.push(format!(
                "another launcher is already running on this PC: this one keeps its settings in {}{}",
                home.dir.display(),
                if home.seeded_from_main {
                    " (copied from the first launcher's file)"
                } else {
                    ""
                }
            )),
            ConfigRole::Override => self.log.push(format!(
                "settings folder set by the environment: {}",
                home.dir.display()
            )),
            ConfigRole::First => {}
        }
    }

    pub fn can_switch_game(&self) -> bool {
        !self.busy() && self.session.game_switch_allowed()
    }

    pub fn open_game(&mut self, profile: &'static S::Game) {
        if !self.select_game(profile) {
            return;
        }
        self.screen = Screen::Game;
        self.refresh();
    }

    pub fn route_play_to_setup(&mut self, profile: &'static S::Game) -> bool {
        let needs_setup = self
            .cards
            .iter()
            .any(|card| card.profile.game_id() == profile.game_id() && card.needs_setup);
        if needs_setup {
            self.open_game(profile);
        }
        needs_setup
    }

    /// Makes `profile` the launcher's game without leaving the page, when a switch is allowed now.
    pub fn choose_game(&mut self, profile: &'static S::Game) -> bool {
        if !self.select_game(profile) {
            return false;
        }
        self.refresh();
        true
    }

    pub fn install_mod_from_home(&mut self, profile: &'static S::Game, ctx: &Context) {
        if self.busy() || !self.select_game(profile) {
            return;
        }
        self.refresh();
        self.start_mod_update(ctx);
    }

    fn select_game(&mut self, profile: &'static S::Game) -> bool {
        if profile.game_id() == self.profile.game_id() {
            return true;
        }
        if !self.can_switch_game() {
            return false;
        }
        self.downloads.cancel();
        self.downloads = DownloadList::default();
        self.profile = profile;
        self.override_text = self
            .config
            .game_dir_for(profile)
            .map(|dir| dir.display().to_string())
            .unwrap_or_default();
        true
    }

    pub fn go_home(&mut self) {
        self.screen = Screen::Home;
        self.refresh();
    }

    pub fn busy(&self) -> bool {
        self.work.is_some()
    }

    pub fn start_install(&mut self, ctx: &Context) {
        let Some(game) = self.game.clone() else {
            return;
        };
        let source = self.dll_source.clone();
        let settings = self.settings.clone();
        let fetch = self.payload_fetch();
        self.log.push("installing...".to_owned());
        self.work = Some(Task::spawn(
            move || run_install_with_payload(game, &settings, source, fetch),
            ctx.clone(),
        ));
    }

    pub fn start_uninstall(&mut self, ctx: &Context) {
        let Some(game) = self.game.clone() else {
            return;
        };
        let settings = self.settings.clone();
        self.log.push("uninstalling...".to_owned());
        self.work = Some(Task::spawn(
            move || run_uninstall(game, &settings),
            ctx.clone(),
        ));
    }

    pub fn export_logs(&mut self) {
        let Some(dir) = data_dir().map(|dir| dir.join(LOGS_FOLDER_NAME)) else {
            self.export_note = Some("No data folder".to_owned());
            return;
        };
        let path = dir.join(format!("{}.txt", chrono::Local::now().format(STAMP_FORMAT)));
        let written = std::fs::create_dir_all(&dir)
            .and_then(|()| std::fs::write(&path, self.log.join("\n") + "\n"));
        self.export_note = Some(match written {
            Ok(()) => format!("Saved {}", path.display()),
            Err(error) => format!("Save failed: {error}"),
        });
    }

    pub fn open_logs_folder(&mut self) {
        let Some(dir) = logs_dir() else {
            self.export_note = Some("No data folder".to_owned());
            return;
        };
        let opened =
            std::fs::create_dir_all(&dir).and_then(|()| open_url(&dir.display().to_string()));
        if let Err(error) = opened {
            self.export_note = Some(format!("Open failed: {error}"));
        }
    }

    pub fn write_new_log_lines(&mut self) {
        let Some(writer) = self.log_writer.as_mut() else {
            return;
        };
        for (index, line) in self.log.iter().enumerate().skip(self.log_written) {
            self.failures.write_details_before(writer, index);
            let _ = writer.write_line(line);
        }
        self.failures.write_details_before(writer, self.log.len());
        self.log_written = self.log.len();
    }

    pub fn apply_override(&mut self) {
        let text = self.override_text.trim();
        let dir = (!text.is_empty()).then(|| PathBuf::from(text));
        self.config.set_game_dir_for(self.profile, dir);
        self.save_config();
        self.refresh();
    }

    pub fn find_game(&mut self) {
        self.override_text.clear();
        self.apply_override();
        match &self.game {
            Some(game) => {
                self.override_text = game.game_dir.display().to_string();
                self.log.push("found the game".to_owned());
            }
            None => self
                .log
                .push("could not find the game: type the folder".to_owned()),
        }
    }

    pub fn save_config(&mut self) {
        let Some(path) = config_path() else {
            return;
        };
        if let Err(error) = self.config.save(&path) {
            self.log.push(format!("could not save settings: {error}"));
        }
    }
}
