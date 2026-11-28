use std::path::Path;

use eframe::egui::vec2;
use egui_kittest::Harness;
use egui_kittest::wgpu::WgpuTestRenderer;
use kindred_launcher::game_setup::draw_setup_page;
use kindred_launcher::launcher::{Launcher, Screen};
use kindred_launcher::pages::{draw, draw_settings};
use kindred_launcher::prerequisites::{ItemStatus, PrerequisiteStep, draw_prerequisite_step};
use kindred_launcher::style::apply_launcher_look;
use kindred_launcher::two_copies::draw_stop_games_button;

#[path = "one_game.rs"]
mod one_game;

use kindred_launcher_core::prerequisites::{Artifact, Payload, Prerequisite, Requirement};
use kindred_launcher_core::settings::SettingValue;
use kindred_launcher_core::setup::{
    CommandSpec, CommandWrapper, SetupEvent, SetupState, SetupStep, VerifySpec,
};
use one_game::{FIELDED_SOLO_GAME, SoloSession, custom_solo_launcher, solo_launcher};

const WINDOW_SIZE_PX: (u32, u32) = (1180, 760);
const STOP_BUTTON_SIZE_PX: (u32, u32) = (320, 80);
const STEP_SIZE_PX: (u32, u32) = (560, 420);
const FAKE_SHA256: &str = "0000000000000000000000000000000000000000000000000000000000000000";
const SNAPSHOT_FOLDER: &str = "launcher-snapshots";

#[test]
fn the_one_game_home_renders() {
    render_screen(Screen::Home, "solo-home");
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
            |ui, launcher| draw_settings(ui, launcher, &mut ()),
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
        .build_ui_state(
            |ui, launcher| draw_stop_games_button(ui, launcher),
            launcher,
        );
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
    launcher.game_setup.apply(SetupEvent::Progress {
        step_id: "warm".to_owned(),
        stage: None,
        done: 3,
        total: Some(10),
        unit: "items".to_owned(),
    });
    let mut harness = Harness::builder()
        .with_size(vec2(STEP_SIZE_PX.0 as f32, STEP_SIZE_PX.1 as f32))
        .with_accessibility_check(false)
        .renderer(WgpuTestRenderer::new())
        .with_context_setup(apply_launcher_look)
        .build_ui_state(|ui, launcher| draw_setup_page(ui, launcher), launcher);
    harness.run();
    let image = harness.render().expect("off-screen render");
    let first = image.get_pixel(0, 0);
    assert!(image.pixels().any(|pixel| pixel != first), "no page drawn");
    save_snapshot(&image, "solo-setup-mid-run");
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
        .build_ui_state(|ui, launcher| draw(ui, launcher, &mut ()), launcher);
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
