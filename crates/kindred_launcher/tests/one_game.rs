use std::path::{Path, PathBuf};

use eframe::egui::{Context, Rect, RichText, Ui, UiBuilder, pos2, vec2};
use kindred_hook::build_gate::PeIdentity;
use kindred_hook::net::LinkFiles;
use kindred_launcher::home::{BannerArtState, GameCard, RowArtLight, card_view, paint_row_art};
use kindred_launcher::launcher::{
    Launcher, OwnGameState, RestartRequest, Screen, Session, SettingsSlot,
};
use kindred_launcher::parts::{MenuValue, command_button, menu_row};
use kindred_launcher::saved::SavedConfig;
use kindred_launcher::setup::LauncherConfig;
use kindred_launcher::style::small_font;
use kindred_launcher_core::AppIdentity;
use kindred_launcher_core::GameProfile;
use kindred_launcher_core::banner_art::{ArtFocus, BannerFacts};
use kindred_launcher_core::install::ModStatus;
use kindred_launcher_core::prerequisites::{Artifact, Payload, Prerequisite, Requirement};
use kindred_launcher_core::profile::{CustomLaunch, LaunchMethod};
use kindred_launcher_core::settings::Settings;
use kindred_launcher_core::settings::{GAME_DIR_SETTING_ID, SettingField};
use kindred_launcher_core::setup::{CommandSpec, CommandWrapper, SetupStep};
use kindred_launcher_core::steam::GameInstall;
use kindred_launcher_core::update::BuildInputs;
use kindred_wire::EnvPrefixes;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const SOLO_GAME_NAME: &str = "Solo Game";
pub const SOLO_APP_NAME: &str = "Solo Together";
const SOLO_GAME_ID: &str = "solo";
const FIELDED_GAME_ID: &str = "fielded";
pub const FIELDED_GAME_DIR: &str = "{home}/Games/solo";
pub const FIELDED_CONFIG_FILE: &str = "{game_dir}/solo.ini";
pub const FIELDED_RENDERERS: &[&str] = &["dx11", "dx12", "vulkan"];
const SOLO_BANNER_TAGS: [&str; 2] = ["Action", "Co-op"];
const SOLO_ART_FOCUS: ArtFocus = ArtFocus { x: 0.5, y: 0.4 };
const SOLO_PAGE_TOP_PX: f32 = 16.0;
const SOLO_PLAY_BUTTON_SIZE_PX: (f32, f32) = (260.0, 52.0);
const SOLO_ROW_TEXT_LEFT_PX: f32 = 24.0;
const SOLO_ROW_TEXT_TOP_PX: f32 = 40.0;
const SOLO_ROW_TEXT_HEIGHT_PX: f32 = 120.0;
const SOLO_ROW_TITLE_SIZE_PX: f32 = 36.0;
const SOLO_ROW_PLAY_SIZE_PX: (f32, f32) = (220.0, 54.0);
const SOLO_ROW_PLAY_BOTTOM_GAP_PX: f32 = 8.0;

pub const SOLO_EXTRAS_SUBDIR: &str = "extras";
pub const SOLO_EXTRA_ID: &str = "solo-extra";
pub const SOLO_EXTRA_DESTINATION: &str = "bin/extra.dll";
pub const SOLO_EXTRA_BYTES: &[u8] = b"solo extra bytes";

pub const SOLO_DOWNLOADS_URL: &str = "https://example.invalid/downloads/manifest.json";

pub const CUSTOM_SOLO_GAME_DIR: &str = "/games/solo-custom";
pub const CUSTOM_SOLO_PREFIX_TEMPLATE: &str = "{game_dir}/prefix";
const CUSTOM_SOLO_GAME_NAME: &str = "Solo Custom";

pub static SOLO_GAME: SoloGame = SoloGame {
    custom: false,
    fields: false,
    steps: false,
    skippable: false,
    extras: false,
    downloads: false,
};
pub static CUSTOM_SOLO_GAME: SoloGame = SoloGame {
    custom: true,
    fields: false,
    steps: false,
    skippable: false,
    extras: false,
    downloads: false,
};
pub static FIELDED_SOLO_GAME: SoloGame = SoloGame {
    custom: false,
    fields: true,
    steps: false,
    skippable: false,
    extras: false,
    downloads: false,
};
pub static STEPS_SOLO_GAME: SoloGame = SoloGame {
    custom: false,
    fields: false,
    steps: true,
    skippable: false,
    extras: false,
    downloads: false,
};
pub static SKIPPABLE_SOLO_GAME: SoloGame = SoloGame {
    custom: false,
    fields: false,
    steps: true,
    skippable: true,
    extras: false,
    downloads: false,
};
pub static EXTRAS_SOLO_GAME: SoloGame = SoloGame {
    custom: false,
    fields: false,
    steps: false,
    skippable: false,
    extras: true,
    downloads: false,
};
pub static DOWNLOADS_SOLO_GAME: SoloGame = SoloGame {
    custom: false,
    fields: false,
    steps: false,
    skippable: false,
    extras: false,
    downloads: true,
};
static SOLO_GAMES: [&SoloGame; 1] = [&SOLO_GAME];
static SOLO_PROFILES: [&dyn GameProfile; 1] = [&SOLO_GAME];

pub static SOLO_APP: AppIdentity = AppIdentity {
    display_name: SOLO_APP_NAME,
    launcher_version: "0.1.0",
    app_dir_name: "solotogether",
    old_app_dir_names: &[],
    env_prefixes: EnvPrefixes {
        current: "SOLOTOGETHER_",
        legacy: "SOLO_COOP_",
    },
    user_agent_name: "solotogether-launcher",
    user_reg_backup_suffix: "solotogether.bak",
    log_bundle_title: "solotogether log bundle",
    github_repo: "nobody/solotogether",
    release_update_url: "https://example.invalid/manifest.json",
    update_public_key_hex: "00",
    build_inputs: BuildInputs {
        channel: None,
        version: Some("0.0.1"),
        dev_update_url: None,
        dev_log_token: None,
        release_public_key_hex: None,
    },
    build_commit: "0000000",
    build_commit_time_text: "0",
    games: &SOLO_PROFILES,
};

#[derive(Debug)]
pub struct SoloGame {
    pub custom: bool,
    pub fields: bool,
    pub steps: bool,
    pub skippable: bool,
    pub extras: bool,
    pub downloads: bool,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SoloSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nickname: Option<String>,
}

#[derive(Default)]
pub struct SoloSession {
    pub apply_settings_calls: usize,
    pub own_running: bool,
    pub own_linked: bool,
}

impl GameProfile for SoloGame {
    fn prerequisites(&self) -> Vec<Prerequisite> {
        if !self.extras {
            return Vec::new();
        }
        vec![Prerequisite {
            id: SOLO_EXTRA_ID.to_owned(),
            title: "Solo extra".to_owned(),
            licence_notice: "Solo extra licence".to_owned(),
            requirement: Requirement::Required,
            artifact: Artifact {
                url: "https://example.invalid/extra.dll".to_owned(),
                sha256: Sha256::digest(SOLO_EXTRA_BYTES)
                    .iter()
                    .map(|byte| format!("{byte:02x}"))
                    .collect(),
                size: Some(SOLO_EXTRA_BYTES.len() as u64),
                payload: Payload::File {
                    destination: SOLO_EXTRA_DESTINATION.to_owned(),
                },
            },
        }]
    }

    fn prerequisites_dir(&self, game_dir: &Path, _settings: &Settings) -> PathBuf {
        if self.extras {
            game_dir.join(SOLO_EXTRAS_SUBDIR)
        } else {
            game_dir.to_path_buf()
        }
    }

    fn download_manifest_url(&self) -> Option<&'static str> {
        self.downloads.then_some(SOLO_DOWNLOADS_URL)
    }

    fn allow_skip_setup(&self) -> bool {
        self.skippable
    }

    fn setup(&self, _settings: &Settings) -> Vec<SetupStep> {
        if !self.steps {
            return Vec::new();
        }
        vec![SetupStep::RunCommand(CommandSpec {
            id: "warm".to_owned(),
            title: "Warm up".to_owned(),
            program: "none".to_owned(),
            args: Vec::new(),
            env: Vec::new(),
            done_marker: None,
            done_key: None,
            wrapper: CommandWrapper::None,
        })]
    }

    fn game_id(&self) -> &'static str {
        if self.fields {
            FIELDED_GAME_ID
        } else {
            SOLO_GAME_ID
        }
    }

    fn settings(&self) -> Vec<SettingField> {
        if !self.fields {
            return Vec::new();
        }
        vec![
            SettingField::path(GAME_DIR_SETTING_ID, "Game folder", true, FIELDED_GAME_DIR),
            SettingField::path("config", "Config file", false, FIELDED_CONFIG_FILE),
            SettingField::bool("windowed", "Windowed", true),
            SettingField::choice("renderer", "Renderer", FIELDED_RENDERERS, "dx12"),
            SettingField::text("nickname", "Nickname", ""),
        ]
    }

    fn display_name(&self) -> &'static str {
        if self.custom {
            CUSTOM_SOLO_GAME_NAME
        } else {
            SOLO_GAME_NAME
        }
    }

    fn steam_app_id(&self) -> &'static str {
        if self.custom { "" } else { "424242" }
    }

    fn uses_steam(&self) -> bool {
        !self.custom
    }

    fn launch_method(&self, _settings: &Settings) -> LaunchMethod {
        if !self.custom {
            return LaunchMethod::SteamProton;
        }
        let mut custom = CustomLaunch::new("umu-run");
        custom.args = vec!["{exe}".to_owned(), "--solo".to_owned()];
        custom.env = vec![
            (
                "WINEPREFIX".to_owned(),
                CUSTOM_SOLO_PREFIX_TEMPLATE.to_owned(),
            ),
            ("PROTONPATH".to_owned(), "GE-Proton".to_owned()),
            ("SOLO_FLAG".to_owned(), "1".to_owned()),
        ];
        custom.prefix_dir = Some(CUSTOM_SOLO_PREFIX_TEMPLATE.to_owned());
        LaunchMethod::Custom(custom)
    }

    fn install_folder_name(&self) -> &'static str {
        "Solo Game"
    }

    fn exe_names(&self) -> &'static [&'static str] {
        &["SoloGame.exe"]
    }

    fn supported_exe_builds(&self) -> &'static [PeIdentity] {
        &[]
    }

    fn loader_dll_name(&self) -> &'static str {
        "solo_loader.dll"
    }

    fn hook_dll_name(&self) -> &'static str {
        "solo_hook.dll"
    }

    fn env_prefixes(&self) -> EnvPrefixes {
        SOLO_APP.env_prefixes
    }

    fn link_files(&self) -> LinkFiles {
        LinkFiles {
            config_file_name: "solotogether.toml",
            old_config_file_names: &[],
            log_file_name: "solotogether.log",
        }
    }

    fn banner(&self) -> BannerFacts {
        BannerFacts {
            tags: &SOLO_BANNER_TAGS,
            focus: SOLO_ART_FOCUS,
        }
    }
}

impl Session for SoloSession {
    type Game = SoloGame;
    type Settings = SoloSettings;
    type Forms = ();
    type PageKey = Screen;

    fn games() -> &'static [&'static SoloGame] {
        &SOLO_GAMES
    }

    fn default_game() -> &'static SoloGame {
        &SOLO_GAME
    }

    fn new_forms(_launcher: &mut Launcher<Self>, _restart: &RestartRequest) {}

    fn frame(_launcher: &mut Launcher<Self>, _forms: &mut (), _now_seconds: f64) {}

    fn on_exit(_launcher: &mut Launcher<Self>, _forms: &mut ()) {}

    fn player_name(launcher: &Launcher<Self>) -> String {
        launcher.config.game.nickname.clone().unwrap_or_default()
    }

    fn own_game_state(launcher: &Launcher<Self>) -> OwnGameState {
        OwnGameState {
            running: launcher.session.own_running,
            linked: launcher.session.own_linked,
        }
    }

    fn apply_settings(launcher: &mut Launcher<Self>) {
        launcher.session.apply_settings_calls += 1;
        launcher.save_config();
    }

    fn has_settings_extra(_slot: SettingsSlot, _launcher: &Launcher<Self>) -> bool {
        false
    }

    fn draw_settings_extra(
        _slot: SettingsSlot,
        _ui: &mut Ui,
        _launcher: &mut Launcher<Self>,
        _forms: &mut (),
    ) {
    }

    fn game_switch_allowed(&self) -> bool {
        true
    }

    fn refresh(_launcher: &mut Launcher<Self>) {}

    fn poll_background(_launcher: &mut Launcher<Self>) {}

    fn tick(_launcher: &mut Launcher<Self>, _now_seconds: f64, _ctx: &Context) {}

    fn before_page(_ui: &mut Ui, _launcher: &mut Launcher<Self>, _forms: &mut ()) -> bool {
        false
    }

    fn page_key(launcher: &Launcher<Self>, _forms: &()) -> Screen {
        launcher.screen
    }

    fn draw_game_bar(_ui: &mut Ui, _launcher: &mut Launcher<Self>, _forms: &mut ()) {}

    fn draw_game_page(ui: &mut Ui, _launcher: &mut Launcher<Self>, _forms: &mut ()) {
        ui.add_space(SOLO_PAGE_TOP_PX);
        command_button(ui, "Play", SOLO_PLAY_BUTTON_SIZE_PX, true, true);
        ui.add_space(SOLO_PAGE_TOP_PX);
        command_button(ui, "Update", SOLO_PLAY_BUTTON_SIZE_PX, false, true);
        command_button(ui, "Repair", SOLO_PLAY_BUTTON_SIZE_PX, false, false);
        ui.add_space(SOLO_PAGE_TOP_PX);
        menu_row(ui, "Mode", MenuValue::Plain("Co-op"), true, true);
        menu_row(ui, "Saves", MenuValue::Plain("Slot 1"), false, true);
        menu_row(ui, "Region", MenuValue::Plain("Auto"), false, false);
    }

    fn home_switch_locked(_launcher: &Launcher<Self>, _forms: &()) -> bool {
        false
    }

    fn draw_home_row(
        ui: &mut Ui,
        rect: Rect,
        launcher: &mut Launcher<Self>,
        _forms: &mut (),
        card: &GameCard<SoloGame>,
        _switch_locked: bool,
    ) {
        if let BannerArtState::Ready(art) =
            launcher.banner_art.state(ui.ctx(), card.profile.game_id())
        {
            paint_row_art(
                ui.painter(),
                rect,
                &art.colour,
                card.profile.banner().focus,
                RowArtLight {
                    shown: 1.0,
                    brightened: 0.0,
                },
            );
        }
        let view = card_view(card, None);
        let text_rect = Rect::from_min_size(
            rect.min + vec2(SOLO_ROW_TEXT_LEFT_PX, SOLO_ROW_TEXT_TOP_PX),
            vec2(
                rect.width() - SOLO_ROW_TEXT_LEFT_PX,
                SOLO_ROW_TEXT_HEIGHT_PX,
            ),
        );
        ui.scope_builder(UiBuilder::new().max_rect(text_rect), |ui| {
            ui.label(RichText::new(view.title).size(SOLO_ROW_TITLE_SIZE_PX));
            ui.label(RichText::new(view.found_text).font(small_font()));
        });
        let play = Rect::from_min_size(
            pos2(
                rect.left() + SOLO_ROW_TEXT_LEFT_PX,
                rect.bottom() - SOLO_ROW_PLAY_BOTTOM_GAP_PX - SOLO_ROW_PLAY_SIZE_PX.1,
            ),
            vec2(SOLO_ROW_PLAY_SIZE_PX.0, SOLO_ROW_PLAY_SIZE_PX.1),
        );
        ui.scope_builder(UiBuilder::new().max_rect(play), |ui| {
            command_button(ui, "Play", SOLO_ROW_PLAY_SIZE_PX, true, view.play_enabled);
        });
    }

    fn draw_overlays(_ui: &mut Ui, _launcher: &mut Launcher<Self>, _forms: &mut ()) {}
}

pub fn solo_config() -> LauncherConfig<SoloSession> {
    LauncherConfig {
        identity: &SOLO_APP,
        theme: None,
        window_icon_png: &[],
        dev_build: true,
        new_session: |_| SoloSession::default(),
    }
}

pub fn solo_launcher() -> Launcher<SoloSession> {
    let mut launcher =
        Launcher::from_parts(&solo_config(), SavedConfig::<SoloSettings>::default(), None);
    launcher.cards = vec![GameCard {
        profile: &SOLO_GAME,
        install: None,
        dll_source: None,
        mod_status: ModStatus::NotInstalled,
        installed_build: None,
        ready_build: None,
        exe_supported: false,
        needs_setup: false,
        other_mod_files: Vec::new(),
    }];
    launcher
}

pub fn custom_solo_launcher() -> Launcher<SoloSession> {
    let mut launcher = solo_launcher();
    let game_dir = std::path::PathBuf::from(CUSTOM_SOLO_GAME_DIR);
    launcher.cards = vec![GameCard {
        profile: &CUSTOM_SOLO_GAME,
        install: Some(GameInstall {
            profile: &CUSTOM_SOLO_GAME,
            steamapps_dir: game_dir.clone(),
            game_dir,
            proton_prefix: None,
        }),
        dll_source: None,
        mod_status: ModStatus::NotInstalled,
        installed_build: None,
        ready_build: None,
        exe_supported: false,
        needs_setup: false,
        other_mod_files: Vec::new(),
    }];
    launcher
}
