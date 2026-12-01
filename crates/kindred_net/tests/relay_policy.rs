use std::time::Duration;

use kindred_net::{
    BACKUP_RELAY_DISCOVERY_WINDOW, HomeRelay, LinkProgress, OUR_RELAY_ANSWER_WAIT,
    OUR_RELAY_DOWN_GRACE, RelayChoice, RelayPolicy, RelayStep, backup_relays, own_relay_only_map,
};

const OURS_UP: HomeRelay = HomeRelay::Ours { connected: true };
const OURS_DOWN: HomeRelay = HomeRelay::Ours { connected: false };
const SHORT: Duration = Duration::from_millis(300);
const TEST_OWN_RELAY_URL: &str = "https://test-relay.example.com";

fn after_ours_answered() -> RelayPolicy {
    let mut policy = RelayPolicy::default();
    policy.observe(SHORT, OURS_UP);
    policy
}

fn settled_with_backups() -> RelayPolicy {
    let mut policy = after_ours_answered();
    policy.observe(SHORT + BACKUP_RELAY_DISCOVERY_WINDOW, OURS_UP);
    policy
}

fn settled_without_backups() -> RelayPolicy {
    let mut policy = after_ours_answered();
    policy.observe(SHORT + BACKUP_RELAY_DISCOVERY_WINDOW, HomeRelay::Backup);
    policy
}

fn own_relay() -> iroh::RelayUrl {
    TEST_OWN_RELAY_URL.parse().expect("the constant parses")
}

#[test]
fn the_starting_relay_map_holds_only_the_own_relay() {
    let map = own_relay_only_map(&own_relay());
    assert_eq!(map.len(), 1);
    assert!(map.contains(&own_relay()));
}

#[test]
fn the_backup_relays_are_the_official_ones_and_never_the_own_relay() {
    let backups = backup_relays();
    assert!(!backups.is_empty());
    assert!(backups.iter().all(|relay| relay.url != own_relay()));
}

#[test]
fn nothing_changes_while_no_relay_is_chosen_and_the_wait_is_not_over() {
    let mut policy = RelayPolicy::default();
    let almost = OUR_RELAY_ANSWER_WAIT - Duration::from_millis(1);
    assert_eq!(
        policy.observe(Duration::ZERO, HomeRelay::NotChosenYet),
        None
    );
    assert_eq!(policy.observe(almost, HomeRelay::NotChosenYet), None);
    assert_eq!(policy.observe(almost, OURS_DOWN), None);
}

#[test]
fn when_our_relay_answers_it_is_home_and_the_official_relays_join_as_backup() {
    let mut policy = RelayPolicy::default();
    assert_eq!(
        policy.observe(SHORT, OURS_UP),
        Some(RelayStep::AddBackups(RelayChoice::OursAnswered {
            after: SHORT
        }))
    );
}

#[test]
fn when_our_relay_stays_silent_the_official_relays_are_added_at_the_wait() {
    let mut policy = RelayPolicy::default();
    assert_eq!(
        policy.observe(OUR_RELAY_ANSWER_WAIT, HomeRelay::NotChosenYet),
        Some(RelayStep::AddBackups(RelayChoice::OursSilent {
            waited: OUR_RELAY_ANSWER_WAIT
        }))
    );
}

#[test]
fn a_relay_that_connects_late_is_still_ours_if_it_is_inside_the_wait() {
    let mut policy = RelayPolicy::default();
    assert_eq!(policy.observe(SHORT, OURS_DOWN), None);
    let late = OUR_RELAY_ANSWER_WAIT - Duration::from_millis(1);
    assert!(matches!(
        policy.observe(late, OURS_UP),
        Some(RelayStep::AddBackups(RelayChoice::OursAnswered { .. }))
    ));
}

#[test]
fn the_wait_for_our_relay_is_five_seconds() {
    assert_eq!(OUR_RELAY_ANSWER_WAIT, Duration::from_secs(5));
}

#[test]
fn after_a_fallback_nothing_is_ever_taken_away_again() {
    let mut policy = RelayPolicy::default();
    policy.observe(OUR_RELAY_ANSWER_WAIT, HomeRelay::NotChosenYet);
    let later = OUR_RELAY_ANSWER_WAIT + Duration::from_secs(600);
    assert_eq!(policy.observe(later, HomeRelay::Backup), None);
    assert_eq!(policy.observe(later, OURS_UP), None);
}

#[test]
fn a_home_that_flipped_to_an_official_relay_while_finding_addresses_is_put_back() {
    let mut policy = after_ours_answered();
    assert_eq!(
        policy.observe(SHORT + Duration::from_secs(1), HomeRelay::Backup),
        None
    );
    assert_eq!(
        policy.observe(SHORT + BACKUP_RELAY_DISCOVERY_WINDOW, HomeRelay::Backup),
        Some(RelayStep::RemoveBackups(RelayChoice::OursKeptHome))
    );
}

#[test]
fn a_home_that_stayed_ours_keeps_the_backups() {
    let mut policy = after_ours_answered();
    assert_eq!(
        policy.observe(SHORT + BACKUP_RELAY_DISCOVERY_WINDOW, OURS_UP),
        None
    );
    let later = SHORT + BACKUP_RELAY_DISCOVERY_WINDOW + Duration::from_secs(60);
    assert_eq!(policy.observe(later, OURS_UP), None);
}

#[test]
fn a_later_flip_to_an_official_relay_while_ours_is_up_removes_the_backups_once() {
    let mut policy = settled_with_backups();
    let later = SHORT + BACKUP_RELAY_DISCOVERY_WINDOW + Duration::from_secs(90);
    assert_eq!(
        policy.observe(later, HomeRelay::Backup),
        Some(RelayStep::RemoveBackups(RelayChoice::OursKeptHome))
    );
    assert_eq!(policy.observe(later, OURS_UP), None);
}

#[test]
fn our_relay_failing_mid_session_with_backups_present_hands_over_after_the_grace() {
    let mut policy = settled_with_backups();
    let down_at = Duration::from_secs(100);
    assert_eq!(policy.observe(down_at, OURS_DOWN), None);
    let almost = down_at + OUR_RELAY_DOWN_GRACE - Duration::from_millis(1);
    assert_eq!(policy.observe(almost, OURS_DOWN), None);
    assert_eq!(
        policy.observe(down_at + OUR_RELAY_DOWN_GRACE, OURS_DOWN),
        Some(RelayStep::KeepBackups(RelayChoice::OursFailedMidSession {
            down_for: OUR_RELAY_DOWN_GRACE
        }))
    );
}

#[test]
fn our_relay_failing_mid_session_with_backups_held_back_adds_them_after_the_grace() {
    let mut policy = settled_without_backups();
    let down_at = Duration::from_secs(100);
    policy.observe(down_at, OURS_DOWN);
    assert_eq!(
        policy.observe(down_at + OUR_RELAY_DOWN_GRACE, OURS_DOWN),
        Some(RelayStep::AddBackups(RelayChoice::OursFailedMidSession {
            down_for: OUR_RELAY_DOWN_GRACE
        }))
    );
}

#[test]
fn a_blip_shorter_than_the_grace_changes_nothing() {
    let mut policy = settled_without_backups();
    let down_at = Duration::from_secs(100);
    policy.observe(down_at, OURS_DOWN);
    assert_eq!(
        policy.observe(down_at + Duration::from_secs(3), OURS_UP),
        None
    );
    let much_later = down_at + Duration::from_secs(300);
    assert_eq!(policy.observe(much_later, OURS_UP), None);
}

#[test]
fn a_home_flip_after_our_relay_went_down_is_a_failure_not_a_reason_to_hold_back() {
    let mut policy = settled_with_backups();
    let down_at = Duration::from_secs(100);
    policy.observe(down_at, OURS_DOWN);
    assert_eq!(
        policy.observe(down_at + Duration::from_secs(2), HomeRelay::Backup),
        None
    );
    assert!(matches!(
        policy.observe(down_at + OUR_RELAY_DOWN_GRACE, HomeRelay::Backup),
        Some(RelayStep::KeepBackups(
            RelayChoice::OursFailedMidSession { .. }
        ))
    ));
}

#[test]
fn a_fallen_back_session_stays_on_the_official_relays_when_ours_returns() {
    let mut policy = settled_with_backups();
    let down_at = Duration::from_secs(100);
    policy.observe(down_at, OURS_DOWN);
    policy.observe(down_at + OUR_RELAY_DOWN_GRACE, OURS_DOWN);
    let back = down_at + Duration::from_secs(120);
    assert_eq!(policy.observe(back, OURS_UP), None);
    assert_eq!(policy.observe(back, HomeRelay::Backup), None);
}

#[test]
fn the_decisions_are_told_in_words_for_the_launcher_log() {
    let line = LinkProgress::RelayDecided(RelayChoice::OursSilent {
        waited: OUR_RELAY_ANSWER_WAIT,
    })
    .describe();
    assert_eq!(
        line,
        "our relay did not answer in 5 s: the official relays are the home relay"
    );
}
