use std::path::PathBuf;

use kindred_launcher::launcher::{BootstrapPlan, plan_bootstrap};
use kindred_launcher_core::update::PayloadTarget;

use crate::one_game::solo_launcher;

fn target_in(dir: &str) -> PayloadTarget {
    PayloadTarget {
        game_id: "solo".to_owned(),
        display_name: "Solo".to_owned(),
        dir: PathBuf::from(dir),
        file_names: vec!["hook.dll".to_owned()],
        dir_prefixes: Vec::new(),
        running_exe_names: Vec::new(),
    }
}

#[test]
fn a_folder_is_marked_tried_only_when_an_attempt_is_really_made() {
    let targets = vec![target_in("/games/a")];
    assert_eq!(
        plan_bootstrap(targets.clone(), &[], false),
        BootstrapPlan::MissingUpdateServer
    );
    assert_eq!(
        plan_bootstrap(targets.clone(), &[], true),
        BootstrapPlan::Attempt(targets.clone())
    );
    let tried = vec![PathBuf::from("/games/a")];
    assert_eq!(
        plan_bootstrap(targets.clone(), &tried, true),
        BootstrapPlan::Nothing
    );
    let both = vec![target_in("/games/a"), target_in("/games/b")];
    assert_eq!(
        plan_bootstrap(both, &tried, true),
        BootstrapPlan::Attempt(vec![target_in("/games/b")])
    );
}

#[test]
fn a_missing_server_or_folder_is_logged_once() {
    let mut launcher = solo_launcher();
    let before = launcher.log.len();
    for _ in 0..20 {
        launcher.log_once("no-update-server", "no update server".to_owned());
    }
    launcher.log_once("no-game-folder", "no game folder".to_owned());
    assert_eq!(launcher.log.len() - before, 2);
}
