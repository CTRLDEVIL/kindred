use kindred_launcher::launcher::DevArgs;

fn arguments(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_owned).collect()
}

#[test]
fn the_second_launchers_arguments_parse_back_to_a_guest_that_joins_and_takes_a_seat() {
    let given = DevArgs::second_launcher_arguments("ticket123");
    let parsed = DevArgs::from_arguments(&given);
    assert!(parsed.guest && parsed.auto_seat);
    assert!(!parsed.auto_start && !parsed.two_copies);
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
fn the_dev_two_copies_argument_asks_for_the_one_click_pair() {
    let parsed = DevArgs::from_arguments(&arguments("--dev-two-copies"));
    assert!(parsed.two_copies && !parsed.guest && !parsed.pair_active());
}
