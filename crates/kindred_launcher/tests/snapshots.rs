use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use eframe::egui::{
    Color32, ColorImage, Rect, TextureHandle, TextureOptions, Ui, UiBuilder, pos2, vec2,
};
use egui_kittest::Harness;
use egui_kittest::wgpu::WgpuTestRenderer;
use fade_scan::{ScanRegion, boosted, region_image, scan_fade};
use kindred_launcher::home::{RowArtLight, paint_row_art};
use kindred_launcher::launcher::{Launcher, Screen};
use kindred_launcher::lobby::{
    LaunchRequest, LobbyGame, LobbyLinkView, LobbyOption, LobbyTone, SaveEntry, Seat,
    draw_lobby_page,
};
use kindred_launcher::pages::{
    SIDE_GUTTER_PX, TOP_BAR_HEIGHT_PX, draw, draw_settings, draw_tab_bar,
};
use kindred_launcher::palette::ground;
use kindred_launcher::parts::{DOUBLE_RULE_HEIGHT_PX, paint_double_rule};
use kindred_launcher::prerequisites::{ItemStatus, PrerequisiteStep, draw_prerequisite_step};
use kindred_launcher::style::apply_launcher_look;
use kindred_launcher::theme::set_theme;
use kindred_launcher::two_copies::{CopyRole, draw_stop_games_button};
use kindred_launcher_core::GameProfile;
use kindred_launcher_core::banner_art::{ArtFocus, SeatFocus};
use kindred_ui_style::KINDRED_THEME;
use kindred_wire::LobbyPayload;

#[path = "fade_scan.rs"]
mod fade_scan;
#[allow(
    dead_code,
    reason = "shared with the other test file, which uses the statics this one does not"
)]
#[path = "one_game.rs"]
mod one_game;

use kindred_launcher_core::prerequisites::{Artifact, Payload, Prerequisite, Requirement};
use kindred_launcher_core::settings::SettingValue;
use kindred_launcher_core::setup::{
    CommandSpec, CommandWrapper, LogLevel, SetupEvent, SetupState, SetupStep, VerifySpec,
};
use one_game::{FIELDED_SOLO_GAME, SOLO_GAME, SoloSession, custom_solo_launcher, solo_launcher};

const WINDOW_SIZE_PX: (u32, u32) = (1180, 760);
const LOBBY_SEATS: [Seat; 2] = [
    Seat {
        id: 0,
        label: "First",
        character_id: "first",
        focus: SeatFocus {
            x: 0.3,
            y: 0.5,
            height_share: 0.8,
        },
        glyph: None,
    },
    Seat {
        id: 1,
        label: "Second",
        character_id: "second",
        focus: SeatFocus {
            x: 0.7,
            y: 0.5,
            height_share: 0.8,
        },
        glyph: None,
    },
];

static HERO_SEATS_IN_USE: AtomicBool = AtomicBool::new(false);
const HERO_SEATS: [Seat; 2] = [
    Seat {
        id: 0,
        label: "Corvo",
        character_id: "corvo",
        focus: SeatFocus {
            x: 0.436,
            y: 0.5,
            height_share: 0.78,
        },
        glyph: None,
    },
    Seat {
        id: 1,
        label: "Emily",
        character_id: "emily",
        focus: SeatFocus {
            x: 0.671,
            y: 0.5,
            height_share: 0.78,
        },
        glyph: None,
    },
];
const STEAM_HERO_PATH_UNDER_HOME: &str =
    ".steam/steam/appcache/librarycache/403640/library_hero.jpg";
const LOBBY_TABS: [(usize, &str); 4] = [
    (0, "New game"),
    (1, "Continue"),
    (2, "Settings"),
    (3, "Logs"),
];
const STOP_BUTTON_SIZE_PX: (u32, u32) = (320, 80);
const STEP_SIZE_PX: (u32, u32) = (560, 580);
const FAKE_SHA256: &str = "0000000000000000000000000000000000000000000000000000000000000000";
const TEST_BANNER_SIZE_PX: (usize, usize) = (1600, 500);
const DARK_BANNER: BannerLook = BannerLook {
    base: 10,
    span: 14.0,
    tint: 4,
};
const BRIGHT_BANNER: BannerLook = BannerLook {
    base: 70,
    span: 120.0,
    tint: 20,
};
const HORIZON_SHARE: f32 = 0.70;
const SKY_TOP_LEVEL: f32 = 24.0;
const SKY_HORIZON_LEVEL: f32 = 84.0;
const SEA_LEVEL: f32 = 20.0;
const DUSK_GLOW_SHARE: f32 = 0.72;
const FADE_BANNER_SIZE_PX: (usize, usize) = (1920, 800);
const FADE_WINDOW_SIZE_PX: (u32, u32) = (640, 420);
const FADE_ART_LEFT_PX: u32 = 20;
const FADE_ART_TOP_PX: u32 = 10;
const FADE_ART_SIZE_PX: (u32, u32) = (600, 400);
const FADE_TOP_EDGE_MARGIN_PX: u32 = 44;
const FADE_BOTTOM_FADE_START_MARGIN_PX: u32 = 8;
const FADE_SOLID_MARGIN_PX: u32 = 104;
const FADE_RIGHT_EDGE_MARGIN_PX: u32 = 72;
const FADE_BANNER_FIRST_LEVEL: f32 = 14.0;
const FADE_BANNER_LEVEL_SPAN: f32 = 10.0;
const FADE_LARGEST_COLUMN_SPIKE: f32 = 0.5;
const FADE_BOOST_FACTOR: f32 = 8.0;
const SNAPSHOT_FOLDER: &str = "launcher-snapshots";

#[derive(Clone, Copy)]
struct BannerLook {
    base: u8,
    span: f32,
    tint: u8,
}

#[test]
fn the_one_game_home_renders() {
    render_screen(Screen::Home, "solo-home");
}

#[test]
fn the_home_row_fills_to_the_bottom_under_art_with_a_hard_horizon() {
    let mut launcher = solo_launcher();
    launcher.screen = Screen::Home;
    launcher
        .banner_art
        .insert_image(SOLO_GAME.game_id(), Some(horizon_banner()));
    launcher
        .game_page_art
        .insert_image(SOLO_GAME.game_id(), Some(horizon_banner()));
    render_launcher(launcher, "solo-home-horizon-banner");
    let mut launcher = solo_launcher();
    launcher.screen = Screen::Home;
    launcher
        .banner_art
        .insert_image(SOLO_GAME.game_id(), Some(smooth_dusk_banner()));
    render_launcher(launcher, "solo-home-smooth-dusk-banner");
    let mut launcher = solo_launcher();
    launcher.screen = Screen::Game;
    launcher
        .game_page_art
        .insert_image(SOLO_GAME.game_id(), Some(horizon_banner()));
    render_launcher(launcher, "solo-game-horizon-banner");
}

#[test]
fn the_home_row_fades_a_dark_banner_smoothly() {
    let mut launcher = solo_launcher();
    launcher.screen = Screen::Home;
    launcher
        .banner_art
        .insert_image(SOLO_GAME.game_id(), Some(test_banner(DARK_BANNER)));
    render_launcher(launcher, "solo-home-dark-banner");
}

#[test]
fn the_row_fade_over_a_dark_row_gradient_banner_shows_no_column_steps() {
    set_theme(&KINDRED_THEME);
    let (width, height) = FADE_BANNER_SIZE_PX;
    let pixels = (0..width * height)
        .map(|index| {
            let row = index / width;
            let level = (FADE_BANNER_FIRST_LEVEL
                + FADE_BANNER_LEVEL_SPAN * row as f32 / height as f32)
                as u8;
            Color32::from_rgb(level, level + 2, level)
        })
        .collect();
    let banner = ColorImage::new([width, height], pixels);
    let mut harness = Harness::builder()
        .with_size(vec2(
            FADE_WINDOW_SIZE_PX.0 as f32,
            FADE_WINDOW_SIZE_PX.1 as f32,
        ))
        .with_accessibility_check(false)
        .renderer(WgpuTestRenderer::new())
        .with_context_setup(apply_launcher_look)
        .build_ui_state(
            |ui, art: &mut Option<TextureHandle>| {
                let texture = art.get_or_insert_with(|| {
                    ui.ctx()
                        .load_texture("fade-banner", banner.clone(), TextureOptions::LINEAR)
                });
                let rect = Rect::from_min_size(
                    pos2(FADE_ART_LEFT_PX as f32, FADE_ART_TOP_PX as f32),
                    vec2(FADE_ART_SIZE_PX.0 as f32, FADE_ART_SIZE_PX.1 as f32),
                );
                let light = RowArtLight {
                    shown: 1.0,
                    brightened: 0.0,
                };
                paint_row_art(
                    ui.painter(),
                    rect,
                    texture,
                    ArtFocus { x: 0.5, y: 0.5 },
                    light,
                );
            },
            None,
        );
    harness.run();
    let image = harness.render().expect("off-screen render");
    let region = ScanRegion {
        left: FADE_ART_LEFT_PX + FADE_SOLID_MARGIN_PX,
        right: FADE_ART_LEFT_PX + FADE_ART_SIZE_PX.0 - FADE_RIGHT_EDGE_MARGIN_PX,
        top: FADE_ART_TOP_PX + FADE_TOP_EDGE_MARGIN_PX,
        bottom: FADE_ART_TOP_PX + FADE_ART_SIZE_PX.1 / 4 - FADE_BOTTOM_FADE_START_MARGIN_PX,
    };
    let fade = region_image(&image, &region);
    save_snapshot(&fade, "row-fade-region");
    save_snapshot(&boosted(&fade, FADE_BOOST_FACTOR), "row-fade-region-x8");
    let scan = scan_fade(&image, &region);
    eprintln!(
        "largest step {} largest column spike {}",
        scan.largest_neighbour_step, scan.largest_column_spike
    );
    assert!(scan.largest_neighbour_step <= 1, "a step over one level");
    assert!(
        scan.largest_column_spike <= FADE_LARGEST_COLUMN_SPIKE,
        "a column-aligned step stands out by {}",
        scan.largest_column_spike
    );
}

#[test]
fn the_game_page_draws_its_banner() {
    let mut launcher = solo_launcher();
    launcher.screen = Screen::Game;
    launcher
        .game_page_art
        .insert_image(SOLO_GAME.game_id(), Some(test_banner(BRIGHT_BANNER)));
    render_launcher(launcher, "solo-game-banner");
}

#[test]
fn the_setup_page_draws_its_banner() {
    let mut launcher = solo_launcher();
    launcher.screen = Screen::Game;
    launcher.game_setup.replace(
        vec![setup_verify_step(), setup_command_step("warm", "Warm up")],
        &SetupState::empty(Path::new("")),
    );
    launcher
        .setup_page_art
        .insert_image(SOLO_GAME.game_id(), Some(test_banner(BRIGHT_BANNER)));
    render_launcher(launcher, "solo-setup-banner");
}

#[test]
fn the_custom_launch_home_renders() {
    let mut launcher = custom_solo_launcher();
    launcher.screen = Screen::Home;
    render_launcher(launcher, "solo-custom-home");
}

#[test]
fn the_one_game_page_renders() {
    render_screen(Screen::Game, "solo-game");
}

#[test]
fn the_settings_page_renders_every_kind_of_field() {
    let mut launcher = solo_launcher();
    launcher.profile = &FIELDED_SOLO_GAME;
    launcher.config.set_setting_for(
        &FIELDED_SOLO_GAME,
        "nickname",
        SettingValue::Text("Mira".to_owned()),
    );
    launcher.refresh_settings();
    let mut harness = Harness::builder()
        .with_size(vec2(WINDOW_SIZE_PX.0 as f32, WINDOW_SIZE_PX.1 as f32))
        .with_accessibility_check(false)
        .renderer(WgpuTestRenderer::new())
        .with_context_setup(apply_launcher_look)
        .build_ui_state(
            |ui, launcher| over_page_area(ui, |ui| draw_settings(ui, launcher, &mut ())),
            launcher,
        );
    harness.run();
    let image = harness.render().expect("off-screen render");
    let first = image.get_pixel(0, 0);
    assert!(image.pixels().any(|pixel| pixel != first), "a blank page");
    save_snapshot(&image, "solo-settings-fields");
}

#[test]
fn the_logs_page_renders() {
    render_screen(Screen::Logs, "solo-logs");
}

#[test]
fn the_stop_games_button_renders() {
    let mut launcher = solo_launcher();
    launcher.two_copies.games_started = true;
    launcher.any_game_running = true;
    let mut harness = Harness::builder()
        .with_size(vec2(
            STOP_BUTTON_SIZE_PX.0 as f32,
            STOP_BUTTON_SIZE_PX.1 as f32,
        ))
        .with_accessibility_check(false)
        .renderer(WgpuTestRenderer::new())
        .with_context_setup(apply_launcher_look)
        .build_ui_state(draw_stop_games_button, launcher);
    harness.run();
    let image = harness.render().expect("off-screen render");
    let first = image.get_pixel(0, 0);
    assert!(
        image.pixels().any(|pixel| pixel != first),
        "no button drawn"
    );
    save_snapshot(&image, "solo-stop-games");
}

#[test]
fn the_prerequisites_step_renders() {
    let mut step = PrerequisiteStep::new(
        vec![
            fake_item("runtime", Requirement::Required, 200_000_000),
            fake_item("upscaler", Requirement::Required, 80_000_000),
            fake_item("extras", Requirement::OptIn, 5_000_000),
        ],
        None,
    );
    step.set_status("runtime", ItemStatus::Verified);
    step.set_status(
        "upscaler",
        ItemStatus::Downloading {
            done: 30_000_000,
            total: Some(80_000_000),
        },
    );
    let mut harness = Harness::builder()
        .with_size(vec2(STEP_SIZE_PX.0 as f32, STEP_SIZE_PX.1 as f32))
        .with_accessibility_check(false)
        .renderer(WgpuTestRenderer::new())
        .with_context_setup(apply_launcher_look)
        .build_ui_state(
            |ui, step| {
                draw_prerequisite_step(ui, step);
            },
            step,
        );
    harness.run();
    let image = harness.render().expect("off-screen render");
    let first = image.get_pixel(0, 0);
    assert!(image.pixels().any(|pixel| pixel != first), "no step drawn");
    save_snapshot(&image, "solo-prerequisites");
}

#[test]
fn the_setup_page_renders_mid_run() {
    let mut launcher = custom_solo_launcher();
    launcher.game_setup.replace(
        vec![
            setup_verify_step(),
            setup_command_step("warm", "Warm up"),
            setup_command_step("last", "Finish"),
        ],
        &SetupState::empty(Path::new("")),
    );
    launcher.game_setup.apply(SetupEvent::StepFinished {
        index: 0,
        id: "verify".to_owned(),
    });
    launcher.game_setup.apply(SetupEvent::StepStarted {
        index: 1,
        id: "warm".to_owned(),
        title: "Warm up".to_owned(),
    });
    let start = Instant::now();
    for (seconds, done) in [(0, 8_000_000), (2, 20_000_000)] {
        launcher.game_setup.apply_at(
            SetupEvent::Progress {
                step_id: "warm".to_owned(),
                stage: None,
                done,
                total: Some(80_000_000),
                unit: "bytes".to_owned(),
            },
            start + Duration::from_secs(seconds),
        );
    }
    for (level, message) in [
        (LogLevel::Info, "compiling shaders for the first scene"),
        (LogLevel::Info, "cache directory ready"),
        (LogLevel::Warn, "one shader took longer than expected"),
    ] {
        launcher.game_setup.apply(SetupEvent::Log {
            step_id: "warm".to_owned(),
            level,
            message: message.to_owned(),
        });
    }
    launcher.screen = Screen::Game;
    render_launcher(launcher, "solo-setup-mid-run");
}

fn test_banner(look: BannerLook) -> ColorImage {
    let (width, height) = TEST_BANNER_SIZE_PX;
    let pixels = (0..width * height)
        .map(|index| {
            let (x, y) = (index % width, index / width);
            let along = (x + y) as f32 / (width + height) as f32;
            let level = look.base + (look.span * along) as u8;
            Color32::from_rgb(level, level.saturating_add(look.tint), level)
        })
        .collect();
    ColorImage::new([width, height], pixels)
}

fn horizon_banner() -> ColorImage {
    let (width, height) = TEST_BANNER_SIZE_PX;
    let pixels = (0..width * height)
        .map(|index| {
            let share = (index / width) as f32 / height as f32;
            let level = if share < HORIZON_SHARE {
                SKY_TOP_LEVEL + (SKY_HORIZON_LEVEL - SKY_TOP_LEVEL) * share / HORIZON_SHARE
            } else {
                SEA_LEVEL
            };
            Color32::from_rgb(level as u8 + 6, level as u8 + 2, level as u8)
        })
        .collect();
    ColorImage::new([width, height], pixels)
}

fn smooth_dusk_banner() -> ColorImage {
    let (width, height) = TEST_BANNER_SIZE_PX;
    let pixels = (0..width * height)
        .map(|index| {
            let share = (index / width) as f32 / height as f32;
            let level = if share < DUSK_GLOW_SHARE {
                let along = share / DUSK_GLOW_SHARE;
                SKY_TOP_LEVEL + (SKY_HORIZON_LEVEL - SKY_TOP_LEVEL) * along * along
            } else {
                let along = (share - DUSK_GLOW_SHARE) / (1.0 - DUSK_GLOW_SHARE);
                SKY_HORIZON_LEVEL + (SEA_LEVEL - SKY_HORIZON_LEVEL) * along.sqrt().min(1.0)
            };
            Color32::from_rgb(level as u8 + 6, level as u8 + 2, level as u8)
        })
        .collect();
    ColorImage::new([width, height], pixels)
}

fn setup_verify_step() -> SetupStep {
    SetupStep::VerifyGameFiles(VerifySpec {
        id: "verify".to_owned(),
        title: "Check the game".to_owned(),
        version: "1.0".to_owned(),
        files: Vec::new(),
    })
}

fn setup_command_step(id: &str, title: &str) -> SetupStep {
    SetupStep::RunCommand(CommandSpec {
        id: id.to_owned(),
        title: title.to_owned(),
        program: "none".to_owned(),
        args: Vec::new(),
        env: Vec::new(),
        done_marker: None,
        done_key: None,
        wrapper: CommandWrapper::None,
    })
}

fn fake_item(id: &str, requirement: Requirement, size: u64) -> Prerequisite {
    Prerequisite {
        id: id.to_owned(),
        title: format!("{id} files"),
        licence_notice: "Vendor licence applies".to_owned(),
        requirement,
        artifact: Artifact {
            url: "https://example.invalid/item.zip".to_owned(),
            sha256: FAKE_SHA256.to_owned(),
            size: Some(size),
            payload: Payload::File {
                destination: format!("{id}.bin"),
            },
        },
    }
}

fn over_whole_window(ui: &mut Ui, draw_page: impl FnOnce(&mut Ui)) {
    let whole = ui.ctx().content_rect();
    ui.scope_builder(UiBuilder::new().max_rect(whole), |ui| {
        ui.set_clip_rect(whole);
        draw_page(ui);
    });
}

fn over_page_area(ui: &mut Ui, draw_page: impl FnOnce(&mut Ui)) {
    let whole = ui.ctx().content_rect();
    ui.painter().rect_filled(whole, 0.0, ground());
    let page = whole.shrink2(vec2(SIDE_GUTTER_PX, SIDE_GUTTER_PX));
    ui.scope_builder(UiBuilder::new().max_rect(page), |ui| {
        ui.set_clip_rect(page);
        draw_page(ui);
    });
}

fn render_screen(screen: Screen, name: &str) {
    let mut launcher = solo_launcher();
    launcher.screen = screen;
    render_launcher(launcher, name);
}

fn render_launcher(launcher: Launcher<SoloSession>, name: &str) {
    let mut harness = Harness::builder()
        .with_size(vec2(WINDOW_SIZE_PX.0 as f32, WINDOW_SIZE_PX.1 as f32))
        .with_accessibility_check(false)
        .renderer(WgpuTestRenderer::new())
        .with_context_setup(apply_launcher_look)
        .build_ui_state(
            |ui, launcher| over_whole_window(ui, |ui| draw(ui, launcher, &mut ())),
            launcher,
        );
    harness.run();
    let image = harness.render().expect("off-screen render");
    assert_eq!((image.width(), image.height()), WINDOW_SIZE_PX);
    let first = image.get_pixel(0, 0);
    assert!(image.pixels().any(|pixel| pixel != first), "a blank page");
    save_snapshot(&image, name);
}

fn save_snapshot(image: &image::RgbaImage, name: &str) {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target")
        .join(SNAPSHOT_FOLDER);
    std::fs::create_dir_all(&folder).expect("snapshot folder");
    image
        .save(folder.join(format!("{name}.png")))
        .expect("png written");
}

impl LobbyGame for SoloSession {
    fn seats() -> &'static [Seat] {
        if HERO_SEATS_IN_USE.load(Ordering::SeqCst) {
            &HERO_SEATS
        } else {
            &LOBBY_SEATS
        }
    }
    fn scan_saves(_launcher: &Launcher<Self>) -> Vec<SaveEntry> {
        Vec::new()
    }
    fn remembered_save(_launcher: &Launcher<Self>) -> Option<u32> {
        None
    }
    fn seat_allowed(_seat: u8, _save: Option<&SaveEntry>, _role: CopyRole) -> bool {
        true
    }
    fn can_start(_launcher: &Launcher<Self>) -> Result<(), String> {
        Ok(())
    }
    fn launch(_launcher: &mut Launcher<Self>, _request: &LaunchRequest) -> Result<(), String> {
        Ok(())
    }
    fn link_view(_launcher: &Launcher<Self>) -> Option<LobbyLinkView> {
        Some(LobbyLinkView {
            role: CopyRole::Host,
            ticket: Some("dt1-q7m2xd-p93fal-w8ltk3-qv7rbn-4hd0se".to_owned()),
            status_line: "Connected".to_owned(),
            status_tone: LobbyTone::Good,
            own_name: "Jay".to_owned(),
            partner_name: Some("Mira".to_owned()),
            partner_line: Some("Ready".to_owned()),
            partner_ping_ms: Some(38),
            members: Vec::new(),
            host_in_game: false,
            game_line: "Ready".to_owned(),
            game_tone: LobbyTone::Good,
            in_process_pair: false,
        })
    }
    fn lobby_options(_launcher: &Launcher<Self>) -> Vec<LobbyOption> {
        [
            ("Names over players", true, false),
            ("Distance", false, true),
            ("Ping", true, true),
        ]
        .into_iter()
        .map(|(label, on, nested)| LobbyOption {
            label: label.to_owned(),
            on,
            nested,
        })
        .collect()
    }
    fn send_lobby(_launcher: &mut Launcher<Self>, _payload: LobbyPayload) {}
    fn take_lobby_inbox(_launcher: &mut Launcher<Self>) -> Vec<LobbyPayload> {
        Vec::new()
    }
    fn leave_lobby(_launcher: &mut Launcher<Self>) {}
}

fn steam_hero_image() -> Option<ColorImage> {
    let home = std::env::var_os("HOME")?;
    let image = image::open(Path::new(&home).join(STEAM_HERO_PATH_UNDER_HOME)).ok()?;
    let rgba = image.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    Some(ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()))
}

fn lobby_launcher(banner: ColorImage) -> Launcher<SoloSession> {
    let mut launcher = solo_launcher();
    launcher
        .banner_art
        .insert_image(SOLO_GAME.game_id(), Some(banner));
    launcher.lobby.saves = (1..=4)
        .map(|id| SaveEntry {
            id,
            label: format!("SLOT{id:02}"),
            detail: "Lv 12  3h".to_owned(),
            seat: Some(0),
        })
        .collect();
    launcher.lobby.save = Some(2);
    launcher.lobby.own_seat = Some(0);
    launcher.lobby.partner_present = true;
    launcher.lobby.partner_seat = Some(1);
    launcher
}

fn render_lobby(launcher: Launcher<SoloSession>, name: &str) {
    let mut harness = Harness::builder()
        .with_size(vec2(WINDOW_SIZE_PX.0 as f32, WINDOW_SIZE_PX.1 as f32))
        .with_accessibility_check(false)
        .renderer(WgpuTestRenderer::new())
        .with_context_setup(apply_launcher_look)
        .build_ui_state(draw_lobby_shell, launcher);
    harness.run();
    let image = harness.render().expect("off-screen render");
    save_snapshot(&image, name);
}

#[test]
fn the_lobby_draws_two_portrait_seats_and_the_saves_on_the_left() {
    HERO_SEATS_IN_USE.store(false, Ordering::SeqCst);
    render_lobby(lobby_launcher(test_banner(BRIGHT_BANNER)), "solo-lobby");
    let Some(hero) = steam_hero_image() else {
        return;
    };
    HERO_SEATS_IN_USE.store(true, Ordering::SeqCst);
    render_lobby(lobby_launcher(hero), "solo-lobby-dishonored-hero");
    HERO_SEATS_IN_USE.store(false, Ordering::SeqCst);
}

fn draw_lobby_shell(ui: &mut Ui, launcher: &mut Launcher<SoloSession>) {
    let mut tab = 1;
    eframe::egui::Panel::top("lobby-snapshot-bar")
        .exact_size(TOP_BAR_HEIGHT_PX)
        .frame(
            eframe::egui::Frame::NONE
                .fill(ground())
                .inner_margin(eframe::egui::Margin::symmetric(SIDE_GUTTER_PX as i8, 0)),
        )
        .show_separator_line(false)
        .show(ui, |ui| draw_tab_bar(ui, &mut tab, launcher, &LOBBY_TABS));
    eframe::egui::CentralPanel::default()
        .frame(eframe::egui::Frame::NONE.fill(ground()))
        .show(ui, |ui| {
            let whole = ui.max_rect();
            paint_double_rule(
                ui.painter(),
                whole.left() + SIDE_GUTTER_PX..=whole.right() - SIDE_GUTTER_PX,
                whole.top(),
            );
            let page = Rect::from_min_max(
                pos2(
                    whole.left() + SIDE_GUTTER_PX,
                    whole.top() + DOUBLE_RULE_HEIGHT_PX + 16.0,
                ),
                pos2(whole.right() - SIDE_GUTTER_PX, whole.bottom()),
            );
            ui.scope_builder(UiBuilder::new().max_rect(page), |ui| {
                draw_lobby_page(ui, launcher);
            });
        });
}
