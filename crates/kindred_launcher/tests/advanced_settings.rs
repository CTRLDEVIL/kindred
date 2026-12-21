use eframe::egui::{Context, Id, Key, Modifiers, Rect, Ui, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use kindred_hook::build_gate::PeIdentity;
use kindred_hook::net::LinkFiles;
use kindred_launcher::home::GameCard;
use kindred_launcher::launcher::{
    Launcher, OwnGameState, RestartRequest, Session, SettingsSlot,
};
use kindred_launcher::pages::{draw_advanced_panel, draw_settings};
use kindred_launcher::saved::SavedConfig;
use kindred_launcher::setup::LauncherConfig;
use kindred_launcher::style::apply_launcher_look;
use kindred_launcher_core::settings::{SettingField, SettingValue, Settings};
use kindred_launcher_core::update::BuildInputs;
use kindred_launcher_core::{AppIdentity, GameProfile};
use kindred_wire::EnvPrefixes;

use crate::one_game::SoloSettings;

const WINDOW_SIZE_PX: (f32, f32) = (1180.0, 760.0);
const FIELD_EDIT_SALT: &str = "settings-field-edit";
const ADV_MODES: &[&str] = &["auto", "on", "off"];

static ADV_GAME: AdvancedTestGame = AdvancedTestGame { with_advanced: true };
static PLAIN_GAME: AdvancedTestGame = AdvancedTestGame {
    with_advanced: false,
};
static ADV_GAMES: [&AdvancedTestGame; 1] = [&ADV_GAME];
static ADV_PROFILES: [&dyn GameProfile; 1] = [&ADV_GAME];

#[derive(Debug)]
struct AdvancedTestGame {
    with_advanced: bool,
}

impl GameProfile for AdvancedTestGame {
    fn game_id(&self) -> &'static str {
        if self.with_advanced { "adv" } else { "plain" }
    }

    fn display_name(&self) -> &'static str {
        "Test Game"
    }

    fn steam_app_id(&self) -> &'static str {
        ""
    }

    fn install_folder_name(&self) -> &'static str {
        "test-game"
    }

    fn exe_names(&self) -> &'static [&'static str] {
        &["test.exe"]
    }

    fn supported_exe_builds(&self) -> &'static [PeIdentity] {
        &[]
    }

    fn loader_dll_name(&self) -> &'static str {
        "loader.dll"
    }

    fn hook_dll_name(&self) -> &'static str {
        "hook.dll"
    }

    fn env_prefixes(&self) -> EnvPrefixes {
        EnvPrefixes {
            current: "TEST_",
            legacy: "TEST_OLD_",
        }
    }

    fn link_files(&self) -> LinkFiles {
        LinkFiles {
            config_file_name: "test.ini",
            old_config_file_names: &[],
            log_file_name: "test.log",
        }
    }

    fn uses_steam(&self) -> bool {
        false
    }

    fn supports_install(&self) -> bool {
        false
    }

    fn settings(&self) -> Vec<SettingField> {
        let mut fields = vec![SettingField::bool("normal_opt", "Normal option", true)];
        if self.with_advanced {
            fields.extend([
                SettingField::bool("diag_flag", "Diag flag", false)
                    .advanced()
                    .group("Diagnostics"),
                SettingField::choice("perf_mode", "Perf mode", ADV_MODES, "auto")
                    .advanced()
                    .group("Performance"),
                SettingField::text("extra_arg", "Extra arg", "default-val")
                    .advanced()
                    .group("Performance"),
            ]);
        }
        fields
    }
}

#[derive(Default)]
struct AdvSession;

#[derive(Default)]
struct PlainSession;

macro_rules! impl_test_session {
    ($session:ty, $games:ident, $default:ident) => {
        impl Session for $session {
            type Game = AdvancedTestGame;
            type Settings = SoloSettings;
            type Forms = ();
            type PageKey = &'static str;

            fn games() -> &'static [&'static Self::Game] {
                &$games
            }

            fn default_game() -> &'static Self::Game {
                &$default
            }

            fn new_forms(_launcher: &mut Launcher<Self>, _restart: &RestartRequest) {}

            fn frame(_launcher: &mut Launcher<Self>, _forms: &mut (), _now_seconds: f64) {}

            fn on_exit(_launcher: &mut Launcher<Self>, _forms: &mut ()) {}

            fn player_name(_launcher: &Launcher<Self>) -> String {
                "Tester".to_owned()
            }

            fn own_game_state(_launcher: &Launcher<Self>) -> OwnGameState {
                OwnGameState {
                    running: false,
                    linked: false,
                }
            }

            fn apply_settings(_launcher: &mut Launcher<Self>) {}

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

            fn before_page(
                _ui: &mut Ui,
                _launcher: &mut Launcher<Self>,
                _forms: &mut (),
            ) -> bool {
                false
            }

            fn page_key(_launcher: &Launcher<Self>, _forms: &()) -> Self::PageKey {
                "test"
            }

            fn draw_game_bar(_ui: &mut Ui, _launcher: &mut Launcher<Self>, _forms: &mut ()) {}

            fn draw_game_page(_ui: &mut Ui, _launcher: &mut Launcher<Self>, _forms: &mut ()) {}

            fn home_switch_locked(_launcher: &Launcher<Self>, _forms: &()) -> bool {
                false
            }

            fn draw_home_row(
                _ui: &mut Ui,
                _rect: Rect,
                _launcher: &mut Launcher<Self>,
                _forms: &mut (),
                _card: &GameCard<Self::Game>,
                _switch_locked: bool,
            ) {
            }

            fn draw_overlays(_ui: &mut Ui, _launcher: &mut Launcher<Self>, _forms: &mut ()) {}
        }
    };
}

static PLAIN_GAMES: [&AdvancedTestGame; 1] = [&PLAIN_GAME];

impl_test_session!(AdvSession, ADV_GAMES, ADV_GAME);
impl_test_session!(PlainSession, PLAIN_GAMES, PLAIN_GAME);

const TEST_IDENTITY: AppIdentity = AppIdentity {
    display_name: "Test Launcher",
    launcher_version: "0.1.0",
    app_dir_name: "test-launcher-adv",
    old_app_dir_names: &[],
    env_prefixes: EnvPrefixes {
        current: "TEST_",
        legacy: "TEST_OLD_",
    },
    user_agent_name: "test-launcher",
    user_reg_backup_suffix: "test.bak",
    log_bundle_title: "test log bundle",
    github_repo: "nobody/test",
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
    games: &ADV_PROFILES,
};

fn adv_config() -> &'static LauncherConfig<AdvSession> {
    static CONFIG: LauncherConfig<AdvSession> = LauncherConfig {
        identity: &TEST_IDENTITY,
        theme: None,
        window_icon_png: &[],
        dev_build: false,
        new_session: |_config| AdvSession,
    };
    &CONFIG
}

fn plain_config() -> &'static LauncherConfig<PlainSession> {
    static CONFIG: LauncherConfig<PlainSession> = LauncherConfig {
        identity: &TEST_IDENTITY,
        theme: None,
        window_icon_png: &[],
        dev_build: false,
        new_session: |_config| PlainSession,
    };
    &CONFIG
}

#[test]
fn advanced_button_hidden_when_profile_has_no_advanced_fields() {
    let launcher = Launcher::from_parts(plain_config(), SavedConfig::default(), None);
    let mut harness = Harness::builder()
        .with_size(vec2(WINDOW_SIZE_PX.0, WINDOW_SIZE_PX.1))
        .with_accessibility_check(false)
        .with_context_setup(apply_launcher_look)
        .build_ui_state(
            |ui, launcher| {
                draw_settings(ui, launcher, &mut ());
                draw_advanced_panel(ui, launcher);
            },
            launcher,
        );
    harness.run();
    assert!(harness.query_by_label("Advanced").is_none());
}

#[test]
fn options_hides_advanced_fields_and_panel_resets_defaults_and_temp_buffers() {
    let mut launcher = Launcher::from_parts(adv_config(), SavedConfig::default(), None);
    launcher.set_setting("normal_opt", SettingValue::Bool(false));
    launcher.set_setting("diag_flag", SettingValue::Bool(true));
    launcher.set_setting("perf_mode", SettingValue::Text("on".to_owned()));
    launcher.set_setting("extra_arg", SettingValue::Text("custom".to_owned()));

    let mut harness = Harness::builder()
        .with_size(vec2(WINDOW_SIZE_PX.0, WINDOW_SIZE_PX.1))
        .with_accessibility_check(false)
        .with_context_setup(apply_launcher_look)
        .build_ui_state(
            |ui, launcher| {
                draw_settings(ui, launcher, &mut ());
                draw_advanced_panel(ui, launcher);
            },
            launcher,
        );
    harness.run();
    assert!(harness.query_by_label("Diag flag").is_none());
    assert!(harness.query_by_label("Perf mode").is_none());

    harness.get_by_label("Advanced").click();
    harness.run();
    assert!(harness.state().advanced_panel_open);
    assert!(harness.query_by_label("Diagnostics").is_some());
    assert!(harness.query_by_label("Performance").is_some());

    let buffer_id = Id::unique((FIELD_EDIT_SALT, "adv", "extra_arg"));
    assert_eq!(
        harness
            .ctx
            .data(|data| data.get_temp::<String>(buffer_id)),
        Some("custom".to_owned())
    );

    harness.get_by_label("Reset to defaults").click();
    harness.run();

    assert!(!harness.state().settings.bool("normal_opt"));
    assert!(!harness.state().settings.bool("diag_flag"));
    assert_eq!(harness.state().settings.choice("perf_mode"), Some("auto"));
    assert_eq!(
        harness.state().settings.text("extra_arg"),
        Some("default-val")
    );
    assert_eq!(
        harness
            .ctx
            .data(|data| data.get_temp::<String>(buffer_id)),
        Some("default-val".to_owned())
    );

    harness.key_press_modifiers(Modifiers::NONE, Key::Escape);
    harness.run();
    assert!(!harness.state().advanced_panel_open);

    harness.state_mut().open_advanced_panel();
    harness.run();
    harness.get_by_label("Close").click();
    harness.run();
    assert!(!harness.state().advanced_panel_open);

    let resolved: Settings = harness.state().config.settings_for(&ADV_GAME, None);
    assert!(!resolved.bool("normal_opt"));
    assert!(!resolved.bool("diag_flag"));
    assert_eq!(resolved.choice("perf_mode"), Some("auto"));
    assert_eq!(resolved.text("extra_arg"), Some("default-val"));
}
