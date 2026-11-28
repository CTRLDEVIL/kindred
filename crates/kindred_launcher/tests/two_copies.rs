use std::path::PathBuf;

use std::collections::VecDeque;

use kindred_launcher::two_copies::{
    CopyEnded, CopyLink, GuestPlan, TwoCopiesSpec, open_linked_pair, remember_output_line,
};
use kindred_launcher_core::second_copy::CopyCommand;
use kindred_net::LoopbackNetwork;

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
    assert!(TwoCopiesSpec::DEFAULT.host_envs.is_empty());
    assert!(TwoCopiesSpec::DEFAULT.guest_envs.is_empty());
}

struct FakeLink {
    name: String,
    port: u16,
    joined_with: Option<String>,
}

fn open_fake(_network: &LoopbackNetwork, name: &str) -> Result<FakeLink, String> {
    let port = if name == "Host" { 1000 } else { 2000 };
    Ok(FakeLink {
        name: name.to_owned(),
        port,
        joined_with: None,
    })
}

impl CopyLink for FakeLink {
    fn host_ticket(&mut self) -> Result<String, String> {
        Ok(format!("ticket-of-{}", self.name))
    }

    fn join_ticket(&mut self, ticket: &str) -> Result<(), String> {
        self.joined_with = Some(ticket.to_owned());
        Ok(())
    }

    fn game_port(&self) -> u16 {
        self.port
    }
}

#[test]
fn the_pair_joins_the_guest_to_the_host_and_reports_both_ports() {
    let pair = open_linked_pair(&TwoCopiesSpec::DEFAULT, open_fake).unwrap();
    assert_eq!(pair.guest.joined_with.as_deref(), Some("ticket-of-Host"));
    assert_eq!(pair.ports.host, 1000);
    assert_eq!(pair.ports.guest, 2000);
}

#[test]
fn a_copys_tail_keeps_only_its_last_output_lines() {
    let mut tail = VecDeque::new();
    for line in [
        "command: proton run game.exe",
        "err: first",
        "out: second",
        "err:   ",
        "err: third",
        "err: fourth",
        "second copy exited with code 1 after 2.0 s",
    ] {
        remember_output_line(&mut tail, line);
    }
    assert_eq!(tail, ["second", "third", "fourth"]);
}

#[test]
fn an_ended_copy_says_how_long_it_ran_and_its_last_words() {
    let ended = CopyEnded {
        code: None,
        seconds: 2.4,
        tail: vec!["X Error of failed request: BadValue".to_owned()],
    };
    assert_eq!(
        ended.describe(),
        "Exited after 2 s (killed): X Error of failed request: BadValue"
    );
}

#[test]
fn games_are_stoppable_only_after_kindred_started_one_that_is_running() {
    let mut launcher = crate::one_game::solo_launcher();
    assert!(!launcher.games_stoppable());
    launcher.any_game_running = true;
    assert!(!launcher.games_stoppable());
    launcher.two_copies.games_started = true;
    assert!(launcher.games_stoppable());
    launcher.stop_games();
    assert!(!launcher.games_stoppable());
    assert!(!launcher.two_copies.games_started);
}
