use std::path::Path;

use eframe::egui::vec2;
use egui_kittest::Harness;
use egui_kittest::wgpu::WgpuTestRenderer;
use kindred_launcher::launcher::Screen;
use kindred_launcher::pages::draw;
use kindred_launcher::style::apply_launcher_look;

#[path = "one_game.rs"]
mod one_game;

use one_game::solo_launcher;

const WINDOW_SIZE_PX: (u32, u32) = (1180, 760);
const SNAPSHOT_FOLDER: &str = "launcher-snapshots";

#[test]
fn the_one_game_home_renders() {
    render_screen(Screen::Home, "solo-home");
}

#[test]
fn the_one_game_page_renders() {
    render_screen(Screen::Game, "solo-game");
}

#[test]
fn the_logs_page_renders() {
    render_screen(Screen::Logs, "solo-logs");
}

fn render_screen(screen: Screen, name: &str) {
    let mut launcher = solo_launcher();
    launcher.screen = screen;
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
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target")
        .join(SNAPSHOT_FOLDER);
    std::fs::create_dir_all(&folder).expect("snapshot folder");
    image
        .save(folder.join(format!("{name}.png")))
        .expect("png written");
}
