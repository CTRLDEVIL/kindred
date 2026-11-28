use kindred_launcher_core::self_check::{
    SELF_CHECK_MISSING_EXIT_CODE, SELF_CHECK_READY_EXIT_CODE, SelfCheckReport, add_build_lines,
    add_launch_section,
};
use kindred_launcher_core::settings::Settings;
use kindred_launcher_core::steam::GameInstall;
use kindred_launcher_core::update::{BuildConfig, Channel};

use crate::made_up_game::MADE_UP_GAME;

fn install_in(name: &str, with_exe: bool) -> GameInstall<crate::made_up_game::MadeUpGame> {
    let game_dir = crate::scratch::fresh_dir(name);
    if with_exe {
        std::fs::write(game_dir.join("MadeUp.exe"), b"MZ").expect("exe writes");
    }
    GameInstall {
        profile: &MADE_UP_GAME,
        steamapps_dir: game_dir.clone(),
        game_dir,
        proton_prefix: None,
    }
}

#[test]
fn a_report_is_ready_only_when_every_line_is_ok() {
    let mut report = SelfCheckReport::default();
    let section = report.section("Game");
    section.line("exe", "found", true);
    assert!(report.ready());
    assert_eq!(report.exit_code(), SELF_CHECK_READY_EXIT_CODE);
    report.section("Setup").line("verify", "waiting", false);
    assert!(!report.ready());
    assert_eq!(report.exit_code(), SELF_CHECK_MISSING_EXIT_CODE);
    assert_eq!(report.problems(), vec!["Setup: verify: waiting".to_owned()]);
    let text = report.render();
    assert!(text.contains("[Game]\n  ok   exe: found\n"));
    assert!(text.contains("  MISS verify: waiting\n"));
    assert!(text.ends_with("not ready\n"));
}

#[test]
fn a_missing_game_exe_is_reported_as_the_missing_command() {
    let game = install_in("self-check-missing", false);
    let mut report = SelfCheckReport::default();
    add_launch_section(report.section("Made Up"), &game, &Settings::default());
    assert!(!report.ready());
    let problems = report.problems();
    assert_eq!(problems.len(), 1);
    assert!(problems[0].contains("game exe not found"), "{problems:?}");
}

#[test]
fn a_steam_game_without_a_compat_folder_names_what_to_do() {
    let game = install_in("self-check-steam", true);
    let mut report = SelfCheckReport::default();
    add_launch_section(report.section("Made Up"), &game, &Settings::default());
    let text = report.render();
    assert!(text.contains("method: Steam + Proton"), "{text}");
    assert!(!report.ready());
    assert!(
        report.problems()[0].contains("start the game once from Steam"),
        "{text}"
    );
}

#[test]
fn build_lines_state_channel_version_commit_and_commit_time_one_per_line() {
    let config = BuildConfig {
        channel: Channel::Release,
        version: "v0.2.0".to_owned(),
        update_url: None,
        log_token: None,
        public_key_hex: String::new(),
    };
    let mut report = SelfCheckReport::default();
    add_build_lines(report.section("Launcher"), &config, "abc1234", "1700000000");
    assert!(report.ready());
    assert_eq!(
        report.render(),
        "[Launcher]\n  ok   channel: release\n  ok   version: v0.2.0\n  ok   commit: abc1234\n  ok   commit_time: 1700000000\nready\n"
    );
}

#[test]
fn build_lines_name_a_dev_build_and_an_unset_version() {
    let config = BuildConfig {
        channel: Channel::Dev,
        version: String::new(),
        update_url: None,
        log_token: None,
        public_key_hex: String::new(),
    };
    let mut report = SelfCheckReport::default();
    add_build_lines(report.section("Launcher"), &config, "unknown", "0");
    let text = report.render();
    assert!(text.contains("channel: dev\n"));
    assert!(text.contains("version: unknown\n"));
}
