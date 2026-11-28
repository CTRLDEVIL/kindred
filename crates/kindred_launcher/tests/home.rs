use eframe::egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use kindred_launcher::launcher::Screen;
use kindred_launcher::pages::draw;
use kindred_launcher::style::apply_launcher_look;
use kindred_launcher_core::GameProfile;

use crate::one_game::{CUSTOM_SOLO_GAME_DIR, SOLO_GAME_NAME, custom_solo_launcher, solo_launcher};

const WINDOW_SIZE_PX: (f32, f32) = (1180.0, 760.0);

#[test]
fn home_draws_the_one_game_the_config_names() {
    let mut harness = Harness::builder()
        .with_size(vec2(WINDOW_SIZE_PX.0, WINDOW_SIZE_PX.1))
        .with_accessibility_check(false)
        .with_context_setup(apply_launcher_look)
        .build_ui_state(|ui, launcher| draw(ui, launcher, &mut ()), solo_launcher());
    harness.run();
    assert_eq!(harness.state().screen, Screen::Home);
    assert_eq!(harness.state().cards.len(), 1);
    assert_eq!(harness.state().profile.display_name(), SOLO_GAME_NAME);
    harness.get_by_label(SOLO_GAME_NAME);
    harness.get_by_label_contains("Not found");
}

#[test]
fn home_shows_a_custom_launch_game_as_found() {
    let mut harness = Harness::builder()
        .with_size(vec2(WINDOW_SIZE_PX.0, WINDOW_SIZE_PX.1))
        .with_accessibility_check(false)
        .with_context_setup(apply_launcher_look)
        .build_ui_state(
            |ui, launcher| draw(ui, launcher, &mut ()),
            custom_solo_launcher(),
        );
    harness.run();
    harness.get_by_label("Solo Custom");
    let install = harness.state().cards[0].install.as_ref().unwrap();
    assert_eq!(install.game_dir.to_string_lossy(), CUSTOM_SOLO_GAME_DIR);
}
