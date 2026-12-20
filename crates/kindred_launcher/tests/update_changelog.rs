use eframe::egui::{Context, Event, Key, Modifiers, PointerButton, Pos2, pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use kindred_launcher::launcher::{ChangelogPanel, UpdateState};
use kindred_launcher::pages::{draw, draw_settings, draw_update_changelog_panel};
use kindred_launcher::saved::SavedConfig;
use kindred_launcher::style::apply_launcher_look;
use kindred_launcher_core::update::{
    AvailableUpdate, FileKind, ManifestFile, UpdatePlan, WhatsNew, parse_manifest,
};

use crate::one_game::{SoloSettings, solo_launcher};

const WINDOW_SIZE_PX: (f32, f32) = (1180.0, 760.0);
const BACKDROP_CLICK_POS_PX: (f32, f32) = (12.0, 12.0);
const PANEL_CENTER_POS_PX: (f32, f32) = (WINDOW_SIZE_PX.0 / 2.0, WINDOW_SIZE_PX.1 / 2.0);

fn sample_update_for_commit(commit: &str, version: &str, extra_json: &str) -> AvailableUpdate {
    let raw = format!(
        r#"{{"channel":"dev","commit":"{commit}","version":"{version}"{extra_json},"files":[]}}"#
    );
    let manifest = parse_manifest(raw.as_bytes()).expect("manifest parses");
    AvailableUpdate {
        manifest,
        plan: UpdatePlan {
            launcher: ManifestFile {
                name: "launcher".to_owned(),
                kind: FileKind::Launcher,
                game: None,
                platform: std::env::consts::OS.to_owned(),
                size: 0,
                sha256: String::new(),
            },
            hooks: Vec::new(),
            game_files: Vec::new(),
        },
        base_url: "http://127.0.0.1:0/".to_owned(),
        user_agent: "kindred-test".to_owned(),
    }
}

fn click_at<S>(harness: &mut Harness<'_, S>, pos: Pos2) {
    harness.event(Event::PointerMoved(pos));
    harness.event(Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    });
    harness.run();
    harness.event(Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    });
    harness.run();
}

fn sample_update(extra_json: &str) -> AvailableUpdate {
    sample_update_for_commit("abcdef123456", "u4", extra_json)
}

#[test]
fn home_update_notice_opens_changelog_panel_and_close_dismisses_it() {
    let mut launcher = solo_launcher();
    launcher.updater.state = UpdateState::Available(Box::new(sample_update(
        r###","changelog":"## Highlights\n- Scrollable changelog panel\nPlain build note\n\n## Networking\n- Lower reconnect delay""###,
    )));
    let mut harness = Harness::builder()
        .with_size(vec2(WINDOW_SIZE_PX.0, WINDOW_SIZE_PX.1))
        .with_accessibility_check(false)
        .with_context_setup(apply_launcher_look)
        .build_ui_state(|ui, launcher| draw(ui, launcher, &mut ()), launcher);
    harness.run();
    assert!(!harness.state().updater.changelog_panel_open());

    harness.get_by_label("Update u4").click();
    harness.run();
    assert_eq!(
        harness.state().updater.changelog_panel,
        Some(ChangelogPanel::Available { install_mod: false })
    );
    assert!(harness.state().updater.changelog_panel_open());
    harness.get_by_label("Highlights");
    harness.get_by_label("Scrollable changelog panel");
    harness.get_by_label("Plain build note");
    harness.get_by_label("Networking");
    harness.get_by_label("Lower reconnect delay");
    harness.get_by_label("Update");
    assert!(harness.query_by_label("Close").is_none());

    harness.get_by_label("Skip update").click();
    harness.run();
    assert!(!harness.state().updater.changelog_panel_open());
    assert!(matches!(
        harness.state().updater.state,
        UpdateState::Available(_)
    ));
    assert!(harness.state_mut().open_update_changelog(false));
    assert!(harness.state().updater.changelog_panel_open());
}

#[test]
fn settings_update_line_opens_legacy_changes_panel_and_apply_starts_update() {
    let mut launcher = solo_launcher();
    launcher.updater.state = UpdateState::Available(Box::new(sample_update(
        r#","changes_schema":1,"changes":[{"kind":"feature","text":"Co-op lobby"},{"kind":"fix","text":"Crash on exit"}]"#,
    )));
    let mut harness = Harness::builder()
        .with_size(vec2(WINDOW_SIZE_PX.0, WINDOW_SIZE_PX.1))
        .with_accessibility_check(false)
        .with_context_setup(apply_launcher_look)
        .build_ui_state(
            |ui, launcher| {
                draw_settings(ui, launcher, &mut ());
                draw_update_changelog_panel(ui, launcher);
            },
            launcher,
        );
    harness.run();
    assert!(!harness.state().updater.changelog_panel_open());

    harness.get_by_label("Update ready: u4").click();
    harness.run();
    assert!(harness.state().updater.changelog_panel_open());
    harness.get_by_label("Update u4");
    harness.get_by_label("Update").click();
    harness.run();

    assert!(!harness.state().updater.changelog_panel_open());
    assert!(matches!(
        harness.state().updater.state,
        UpdateState::Updating | UpdateState::Failed(_)
    ));
}

#[test]
fn panel_renders_empty_changelog_and_blocks_apply_while_game_runs() {
    let mut launcher = solo_launcher();
    assert!(!launcher.open_update_changelog(false));
    assert!(!launcher.open_whats_new_changelog());

    launcher.any_game_running = true;
    launcher.updater.state = UpdateState::Available(Box::new(sample_update("")));
    assert!(launcher.open_update_changelog(true));

    let mut harness = Harness::builder()
        .with_size(vec2(WINDOW_SIZE_PX.0, WINDOW_SIZE_PX.1))
        .with_accessibility_check(false)
        .with_context_setup(apply_launcher_look)
        .build_ui_state(|ui, launcher| draw(ui, launcher, &mut ()), launcher);
    harness.run();

    harness.get_by_label("No listed changes");
    harness.get_by_label("Close the game first");
    harness.get_by_label("Update").click();
    harness.run();
    assert!(harness.state().updater.changelog_panel_open());
    assert!(matches!(
        harness.state().updater.state,
        UpdateState::Available(_)
    ));
}

#[test]
fn whats_new_panel_opens_without_an_apply_button() {
    let mut launcher = solo_launcher();
    launcher.updater.whats_new = Some(WhatsNew {
        version: Some("u4".to_owned()),
        commit: "abcdef123456".to_owned(),
        changes: Vec::new(),
        changelog: Some("## Fixed\n- Audio crackle".to_owned()),
    });
    assert!(launcher.open_whats_new_changelog());

    let mut harness = Harness::builder()
        .with_size(vec2(WINDOW_SIZE_PX.0, WINDOW_SIZE_PX.1))
        .with_accessibility_check(false)
        .with_context_setup(apply_launcher_look)
        .build_ui_state(|ui, launcher| draw(ui, launcher, &mut ()), launcher);
    harness.run();

    harness.get_by_label("What's new in u4");
    harness.get_by_label("Audio crackle");
    assert!(harness.query_by_label("Update").is_none());
    assert!(harness.query_by_label("Skip update").is_none());
    harness.get_by_label("Close").click();
    harness.run();
    assert!(!harness.state().updater.changelog_panel_open());
}

#[test]
fn available_update_check_auto_opens_changelog_panel_and_skip_keeps_update_available() {
    let ctx = Context::default();
    let mut launcher = solo_launcher();
    launcher.finish_check(
        Ok(Some(sample_update(
            r###","changelog":"## Highlights\n- Launch prompt""###,
        ))),
        &ctx,
    );
    assert_eq!(
        launcher.updater.changelog_panel,
        Some(ChangelogPanel::Available { install_mod: false })
    );
    assert!(launcher.updater.changelog_panel_open());
    assert!(matches!(launcher.updater.state, UpdateState::Available(_)));

    launcher.close_changelog_panel();
    assert!(!launcher.updater.changelog_panel_open());
    assert!(matches!(launcher.updater.state, UpdateState::Available(_)));
    assert!(launcher.open_update_changelog(false));
    assert!(launcher.updater.changelog_panel_open());
}

#[test]
fn direct_apply_checks_skip_auto_opening_changelog_panel() {
    let ctx = Context::default();

    let mut mod_update = solo_launcher();
    mod_update.config.update_url = Some("http://127.0.0.1:0/manifest.json".to_owned());
    assert!(mod_update.update_url().is_some());
    mod_update.updater.state = UpdateState::Checking;
    mod_update.start_mod_update(&ctx);
    mod_update.finish_check(Ok(Some(sample_update(""))), &ctx);
    assert!(!mod_update.updater.changelog_panel_open());
    assert!(matches!(
        mod_update.updater.state,
        UpdateState::Updating | UpdateState::Failed(_)
    ));

    let mut dev_update = solo_launcher();
    dev_update.config.update_url = Some("http://127.0.0.1:0/manifest.json".to_owned());
    assert!(dev_update.update_url().is_some());
    dev_update.dev.update_now = true;
    dev_update.updater.state = UpdateState::Checking;
    dev_update.tick(0.0, &ctx);
    dev_update.finish_check(Ok(Some(sample_update(""))), &ctx);
    assert!(!dev_update.updater.changelog_panel_open());
    assert!(matches!(
        dev_update.updater.state,
        UpdateState::Updating | UpdateState::Failed(_)
    ));
}

#[test]
fn settings_updates_hides_inline_changelog_and_always_shows_changelog_button() {
    let mut harness = Harness::builder()
        .with_size(vec2(WINDOW_SIZE_PX.0, WINDOW_SIZE_PX.1))
        .with_accessibility_check(false)
        .with_context_setup(apply_launcher_look)
        .build_ui_state(
            |ui, launcher| {
                draw_settings(ui, launcher, &mut ());
                draw_update_changelog_panel(ui, launcher);
            },
            solo_launcher(),
        );
    harness.run();
    harness.get_by_label("Changelog").click();
    harness.run();
    assert!(!harness.state().updater.changelog_panel_open());

    harness.state_mut().updater.whats_new = Some(WhatsNew {
        version: Some("u4".to_owned()),
        commit: "abcdef123456".to_owned(),
        changes: Vec::new(),
        changelog: Some("## Fixed\n- Inline hidden note".to_owned()),
    });
    harness.run();
    assert!(harness.query_by_label("Inline hidden note").is_none());
    assert!(harness.query_by_label("What's new in u4").is_none());

    harness.get_by_label("Changelog").click();
    harness.run();
    assert_eq!(
        harness.state().updater.changelog_panel,
        Some(ChangelogPanel::WhatsNew)
    );
    harness.get_by_label("Inline hidden note");
    harness.get_by_label("Close").click();
    harness.run();
    assert!(!harness.state().updater.changelog_panel_open());

    harness.state_mut().updater.state = UpdateState::Available(Box::new(sample_update(
        r###","changelog":"## Highlights\n- Available update note""###,
    )));
    harness.run();
    assert!(harness.query_by_label("Available update note").is_none());

    harness.get_by_label("Changelog").click();
    harness.run();
    assert_eq!(
        harness.state().updater.changelog_panel,
        Some(ChangelogPanel::Available { install_mod: false })
    );
    harness.get_by_label("Available update note");
    harness.get_by_label("Skip update").click();
    harness.run();
    assert!(!harness.state().updater.changelog_panel_open());
    assert!(matches!(
        harness.state().updater.state,
        UpdateState::Available(_)
    ));
}

#[test]
fn skip_available_update_persists_commit_and_suppresses_reopen_until_newer_commit() {
    let ctx = Context::default();
    let mut launcher = solo_launcher();
    assert!(!launcher.skip_available_update());
    assert_eq!(launcher.session.apply_settings_calls, 0);

    launcher.finish_check(
        Ok(Some(sample_update_for_commit("abcdef123456", "u4", ""))),
        &ctx,
    );
    assert_eq!(
        launcher.updater.changelog_panel,
        Some(ChangelogPanel::Available { install_mod: false })
    );
    assert!(launcher.updater.changelog_panel_open());

    assert!(launcher.skip_available_update());
    assert!(!launcher.updater.changelog_panel_open());
    assert_eq!(
        launcher.config.skipped_update_commit.as_deref(),
        Some("abcdef123456")
    );
    assert_eq!(launcher.session.apply_settings_calls, 1);
    assert!(matches!(launcher.updater.state, UpdateState::Available(_)));

    launcher.finish_check(
        Ok(Some(sample_update_for_commit("abcdef123456", "u4", ""))),
        &ctx,
    );
    assert!(!launcher.updater.changelog_panel_open());
    assert!(matches!(launcher.updater.state, UpdateState::Available(_)));

    assert!(launcher.open_update_changelog(false));
    assert!(launcher.updater.changelog_panel_open());
    launcher.close_changelog_panel();
    assert!(!launcher.updater.changelog_panel_open());

    launcher.finish_check(
        Ok(Some(sample_update_for_commit("999999eeeeee", "u5", ""))),
        &ctx,
    );
    assert_eq!(
        launcher.updater.changelog_panel,
        Some(ChangelogPanel::Available { install_mod: false })
    );
    assert!(launcher.updater.changelog_panel_open());
}

#[test]
fn applying_update_clears_skipped_update_commit() {
    let ctx = Context::default();
    let mut launcher = solo_launcher();
    launcher.finish_check(Ok(Some(sample_update(""))), &ctx);
    assert!(launcher.skip_available_update());
    assert_eq!(
        launcher.config.skipped_update_commit.as_deref(),
        Some("abcdef123456")
    );
    assert_eq!(launcher.session.apply_settings_calls, 1);

    assert!(launcher.open_update_changelog(false));
    assert!(launcher.apply_changelog_update(&ctx));
    assert_eq!(launcher.config.skipped_update_commit, None);
    assert_eq!(launcher.session.apply_settings_calls, 2);
}

#[test]
fn available_update_panel_requires_explicit_choice_and_persists_skip() {
    let mut launcher = solo_launcher();
    launcher.updater.state = UpdateState::Available(Box::new(sample_update(
        r###","changelog":"## Highlights\n- Explicit choice""###,
    )));
    assert!(launcher.open_update_changelog(false));

    let mut harness = Harness::builder()
        .with_size(vec2(WINDOW_SIZE_PX.0, WINDOW_SIZE_PX.1))
        .with_accessibility_check(false)
        .with_context_setup(apply_launcher_look)
        .build_ui_state(
            |ui, launcher| {
                draw_settings(ui, launcher, &mut ());
                draw_update_changelog_panel(ui, launcher);
            },
            launcher,
        );
    harness.run();
    assert!(harness.state().updater.changelog_panel_open());

    click_at(
        &mut harness,
        pos2(BACKDROP_CLICK_POS_PX.0, BACKDROP_CLICK_POS_PX.1),
    );
    assert!(harness.state().updater.changelog_panel_open());
    assert_eq!(harness.state().config.skipped_update_commit, None);
    assert_eq!(harness.state().session.apply_settings_calls, 0);

    harness.key_press(Key::Escape);
    harness.run();
    assert!(harness.state().updater.changelog_panel_open());
    assert_eq!(harness.state().config.skipped_update_commit, None);
    assert_eq!(harness.state().session.apply_settings_calls, 0);

    harness.get_by_label("Skip update").click();
    harness.run();
    assert!(!harness.state().updater.changelog_panel_open());
    assert!(matches!(
        harness.state().updater.state,
        UpdateState::Available(_)
    ));
    assert_eq!(
        harness.state().config.skipped_update_commit.as_deref(),
        Some("abcdef123456")
    );
    assert_eq!(harness.state().session.apply_settings_calls, 1);

    harness.get_by_label("Changelog").click();
    harness.run();
    assert!(harness.state().updater.changelog_panel_open());
}

#[test]
fn whats_new_panel_closes_on_outside_click_or_escape_but_not_inside_click() {
    let mut launcher = solo_launcher();
    launcher.updater.whats_new = Some(WhatsNew {
        version: Some("u4".to_owned()),
        commit: "abcdef123456".to_owned(),
        changes: Vec::new(),
        changelog: Some("## Fixed\n- Modal layering".to_owned()),
    });
    assert!(launcher.open_whats_new_changelog());

    let mut harness = Harness::builder()
        .with_size(vec2(WINDOW_SIZE_PX.0, WINDOW_SIZE_PX.1))
        .with_accessibility_check(false)
        .with_context_setup(apply_launcher_look)
        .build_ui_state(|ui, launcher| draw(ui, launcher, &mut ()), launcher);
    harness.run();
    assert!(harness.state().updater.changelog_panel_open());

    click_at(
        &mut harness,
        pos2(PANEL_CENTER_POS_PX.0, PANEL_CENTER_POS_PX.1),
    );
    assert!(harness.state().updater.changelog_panel_open());

    click_at(
        &mut harness,
        pos2(BACKDROP_CLICK_POS_PX.0, BACKDROP_CLICK_POS_PX.1),
    );
    assert!(!harness.state().updater.changelog_panel_open());

    assert!(harness.state_mut().open_whats_new_changelog());
    harness.run();
    assert!(harness.state().updater.changelog_panel_open());

    harness.key_press(Key::Escape);
    harness.run();
    assert!(!harness.state().updater.changelog_panel_open());
}

#[test]
fn saved_config_round_trips_skipped_update_commit() {
    let default_config = SavedConfig::<SoloSettings>::default();
    assert_eq!(default_config.skipped_update_commit, None);
    let default_rendered = default_config.render();
    assert!(!default_rendered.contains("skipped_update_commit"));
    assert_eq!(
        SavedConfig::<SoloSettings>::parse(&default_rendered),
        default_config
    );

    let skipped_config = SavedConfig::<SoloSettings> {
        skipped_update_commit: Some("abcdef123456".to_owned()),
        ..Default::default()
    };
    let skipped_rendered = skipped_config.render();
    assert!(skipped_rendered.contains("skipped_update_commit"));
    let parsed = SavedConfig::<SoloSettings>::parse(&skipped_rendered);
    assert_eq!(parsed, skipped_config);
    assert_eq!(
        parsed.skipped_update_commit.as_deref(),
        Some("abcdef123456")
    );
}
