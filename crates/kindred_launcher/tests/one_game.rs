use eframe::egui::{Context, Rect, RichText, Ui, UiBuilder, vec2};
use kindred_hook::build_gate::PeIdentity;
use kindred_hook::net::LinkFiles;
use kindred_launcher::home::{GameCard, card_view};
use kindred_launcher::launcher::{
    Launcher, OwnGameState, RestartRequest, Screen, Session, SettingsSlot,
};
use kindred_launcher::saved::SavedConfig;
use kindred_launcher::setup::LauncherConfig;
use kindred_launcher::style::{body_font, small_font};
use kindred_launcher_core::AppIdentity;
use kindred_launcher_core::GameProfile;
use kindred_launcher_core::banner_art::{ArtFocus, BannerFacts};
use kindred_launcher_core::install::ModStatus;
use kindred_launcher_core::update::BuildInputs;
use kindred_ui_style::{
    ConsoleStrings, GameLook, GameMark, Palette, SANS_REGULAR_FONT_BYTES, SerifFace, Theme,
    TitleFace,
};
use kindred_wire::EnvPrefixes;
use serde::{Deserialize, Serialize};

pub const SOLO_GAME_NAME: &str = "Solo Game";
pub const SOLO_APP_NAME: &str = "Solo Together";
const SOLO_GAME_ID: &str = "solo";
const SOLO_BANNER_TAGS: [&str; 2] = ["Action", "Co-op"];
const SOLO_ART_FOCUS: ArtFocus = ArtFocus { x: 0.5, y: 0.4 };
const SOLO_ROW_TEXT_LEFT_PX: f32 = 24.0;
const SOLO_ROW_TEXT_TOP_PX: f32 = 40.0;
const SOLO_ROW_TEXT_HEIGHT_PX: f32 = 80.0;

#[derive(Debug)]
pub struct SoloGame;

pub static SOLO_GAME: SoloGame = SoloGame;
static SOLO_GAMES: [&SoloGame; 1] = [&SOLO_GAME];
static SOLO_PROFILES: [&dyn GameProfile; 1] = [&SOLO_GAME];

const SOLO_LOOKS: [GameLook; 1] = [GameLook {
    game_id: SOLO_GAME_ID,
    mark: GameMark::Diamond,
    title_face: TitleFace::SpacedCapitals,
}];

const SOLO_PALETTE: Palette = Palette {
    ground: [0x14, 0x18, 0x1c, 255],
    band: [0x1a, 0x20, 0x26, 255],
    ink: [0xd6, 0xde, 0xe6, 255],
    ink_muted: [0x9a, 0xa6, 0xb2, 255],
    ink_unavailable: [0x62, 0x6c, 0x76, 255],
    ink_on_sand: [0x14, 0x18, 0x1c, 255],
    ink_muted_on_sand: [0x4a, 0x54, 0x5e, 255],
    sand: [0xd6, 0xde, 0xe6, 255],
    hard_shadow: [0x3a, 0x44, 0x4e, 255],
    hairline: [0xd6, 0xde, 0xe6, 38],
    hairline_strong: [0xd6, 0xde, 0xe6, 87],
    grid_line: [0xd6, 0xde, 0xe6, 9],
    hatch_line: [0xd6, 0xde, 0xe6, 26],
    hatch_line_dense: [0xd6, 0xde, 0xe6, 51],
    hover_wash: [0xd6, 0xde, 0xe6, 15],
    ready: [0x8c, 0xc2, 0x8c, 255],
    not_ready: [0xdf, 0x8e, 0x73, 255],
    ready_on_sand: [0x2a, 0x55, 0x2a, 255],
    not_ready_on_sand: [0x8e, 0x34, 0x20, 255],
    scan_line: [0, 0, 0, 46],
};

pub static SOLO_THEME: Theme = Theme {
    palette: SOLO_PALETTE,
    serif_face: SerifFace {
        family_name: "Solo Serif",
        bytes: SANS_REGULAR_FONT_BYTES,
    },
    art_tint: [255, 255, 255, 255],
    game_looks: &SOLO_LOOKS,
    console_strings: ConsoleStrings {
        failed_word: "FAILED",
        lobby_label: "LOBBY",
        lobby_word: "READY",
    },
};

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

impl GameProfile for SoloGame {
    fn game_id(&self) -> &'static str {
        SOLO_GAME_ID
    }

    fn display_name(&self) -> &'static str {
        SOLO_GAME_NAME
    }

    fn steam_app_id(&self) -> &'static str {
        "424242"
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

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SoloSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nickname: Option<String>,
}

pub struct SoloSession;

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

    fn own_game_state(_launcher: &Launcher<Self>) -> OwnGameState {
        OwnGameState {
            running: false,
            linked: false,
        }
    }

    fn apply_settings(launcher: &mut Launcher<Self>) {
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

    fn draw_game_page(_ui: &mut Ui, _launcher: &mut Launcher<Self>, _forms: &mut ()) {}

    fn home_switch_locked(_launcher: &Launcher<Self>, _forms: &()) -> bool {
        false
    }

    fn draw_home_row(
        ui: &mut Ui,
        rect: Rect,
        _launcher: &mut Launcher<Self>,
        _forms: &mut (),
        card: &GameCard<SoloGame>,
        _switch_locked: bool,
    ) {
        let view = card_view(card, None);
        let text_rect = Rect::from_min_size(
            rect.min + vec2(SOLO_ROW_TEXT_LEFT_PX, SOLO_ROW_TEXT_TOP_PX),
            vec2(
                rect.width() - SOLO_ROW_TEXT_LEFT_PX,
                SOLO_ROW_TEXT_HEIGHT_PX,
            ),
        );
        ui.scope_builder(UiBuilder::new().max_rect(text_rect), |ui| {
            ui.label(RichText::new(view.title).font(body_font()));
            ui.label(RichText::new(view.found_text).font(small_font()));
        });
    }

    fn draw_overlays(_ui: &mut Ui, _launcher: &mut Launcher<Self>, _forms: &mut ()) {}
}

pub fn solo_config() -> LauncherConfig<SoloSession> {
    LauncherConfig {
        identity: &SOLO_APP,
        theme: &SOLO_THEME,
        window_icon_png: &[],
        dev_build: true,
        new_session: |_| SoloSession,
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
    }];
    launcher
}
