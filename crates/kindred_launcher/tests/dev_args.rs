use kindred_launcher::launcher::DevArgs;
use kindred_launcher::lobby::{LobbyState, SaveEntry};
use kindred_launcher::two_copies::CopyRole;

fn arguments(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_owned).collect()
}

#[test]
fn the_second_launchers_arguments_parse_back_to_a_guest_that_joins_and_readies() {
    let given = DevArgs::second_launcher_arguments("ticket123");
    let parsed = DevArgs::from_arguments(&given);
    assert!(parsed.guest && parsed.auto_seat && parsed.auto_ready);
    assert!(!parsed.auto_start);
    assert_eq!(parsed.join.as_deref(), Some("ticket123"));
    assert!(parsed.pair_active());
}

#[test]
fn no_arguments_mean_no_dev_behaviour() {
    let parsed = DevArgs::from_arguments(&arguments("--tab settings"));
    assert_eq!(parsed, DevArgs::default());
    assert!(!parsed.pair_active());
}

#[test]
fn the_host_of_a_pair_picks_and_starts_by_itself() {
    let host = DevArgs::for_host_of_pair();
    assert!(host.auto_seat && host.auto_start && host.pair_active());
    assert!(!host.guest);
}

#[test]
fn a_dangling_join_argument_has_no_ticket() {
    assert_eq!(DevArgs::from_arguments(&arguments("--join")).join, None);
}

#[test]
fn a_guest_readies_only_once_the_partners_seat_is_known() {
    let mut lobby = LobbyState {
        own_seat: Some(1),
        saves: vec![SaveEntry {
            id: 1,
            label: String::new(),
            detail: String::new(),
            seat: Some(0),
        }],
        ..LobbyState::default()
    };
    assert!(!lobby.auto_ready_wanted(CopyRole::Guest, true));
    lobby.partner_arrived();
    assert!(!lobby.auto_ready_wanted(CopyRole::Guest, true));
    lobby.partner_picked(CopyRole::Guest, 0, &[], |_| true);
    assert!(lobby.auto_ready_wanted(CopyRole::Guest, true));
    assert!(!lobby.auto_ready_wanted(CopyRole::Guest, false));
    lobby.set_own_ready(true);
    assert!(!lobby.auto_ready_wanted(CopyRole::Guest, true));
}
