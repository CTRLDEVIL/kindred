use std::path::PathBuf;

use kindred_launcher::two_copies::{GuestPlan, TwoCopiesSpec};
use kindred_launcher_core::second_copy::CopyCommand;

const DELAY_SECONDS: f64 = 10.0;

fn plan() -> GuestPlan {
    GuestPlan {
        command: CopyCommand {
            program: PathBuf::from("game"),
            args: Vec::new(),
            envs: Vec::new(),
            current_dir: PathBuf::from("."),
        },
        log_file_name: "guest.log".to_owned(),
        delay_seconds: DELAY_SECONDS,
        host_linked_at: None,
    }
}

#[test]
fn guest_waits_for_the_host_link_then_the_delay() {
    let mut plan = plan();
    assert!(!plan.due(false, 100.0));
    assert!(!plan.due(true, 100.0));
    assert!(!plan.due(true, 105.0));
    assert!(plan.due(true, 110.0));
}

#[test]
fn guest_delay_counts_from_the_first_link_only() {
    let mut plan = plan();
    assert!(!plan.due(true, 0.0));
    assert!(!plan.due(false, 5.0));
    assert!(plan.due(false, 12.0));
}

#[test]
fn default_spec_adds_no_game_arguments() {
    assert!(TwoCopiesSpec::DEFAULT.host_args.is_empty());
    assert!(TwoCopiesSpec::DEFAULT.guest_args.is_empty());
}
