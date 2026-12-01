use kindred_hook::ping::{
    MOST_PINGS_ALIVE_PER_PLAYER, PING_FADE_OUT_MS, PING_LIFETIME_MS, PING_MIN_GAP_MS,
    PING_POINT_AHEAD_METRES, PingBoard, PingCandidate, PingRateLimit, PressEdge, WorldPing,
    pick_ping_target, ping_label, ping_point_is_sane, ping_slot_colour,
};

const SCREEN: [f32; 2] = [1920.0, 1080.0];

fn ping(owner: u8, born_ms: u64) -> WorldPing<u32> {
    WorldPing {
        owner,
        point: [1.0, 2.0, 3.0],
        target: None,
        born_ms,
    }
}

fn candidate(id: u32, x: f32) -> PingCandidate<u32> {
    PingCandidate {
        id,
        position: [x, 0.0, 0.0],
    }
}

fn screen_of_x(point: [f32; 3]) -> Option<[f32; 2]> {
    (point[0] >= 0.0).then_some([point[0], SCREEN[1] * 0.5])
}

#[test]
fn a_ping_lives_six_seconds_and_fades_in_the_last_one() {
    let ping = ping(0, 1_000);
    assert!(ping.is_alive(1_000 + PING_LIFETIME_MS - 1));
    assert!(!ping.is_alive(1_000 + PING_LIFETIME_MS));
    assert_eq!(ping.alpha(1_000), 1.0);
    assert_eq!(ping.alpha(1_000 + PING_LIFETIME_MS - PING_FADE_OUT_MS), 1.0);
    let halfway = ping.alpha(1_000 + PING_LIFETIME_MS - PING_FADE_OUT_MS / 2);
    assert!((halfway - 0.5).abs() < 1.0e-4);
    assert_eq!(ping.alpha(1_000 + PING_LIFETIME_MS), 0.0);
}

#[test]
fn a_ping_from_the_future_counts_as_new() {
    assert_eq!(ping(0, 5_000).age_ms(1_000), 0);
}

#[test]
fn a_fourth_ping_of_one_player_drops_that_players_oldest() {
    let mut board = PingBoard::default();
    for born in 0..4 {
        board.add(ping(1, born));
    }
    assert_eq!(board.pings_of(1), MOST_PINGS_ALIVE_PER_PLAYER);
    let births: Vec<u64> = board.alive(10).map(|ping| ping.born_ms).collect();
    assert_eq!(births, vec![1, 2, 3]);
}

#[test]
fn the_cap_is_per_player() {
    let mut board = PingBoard::default();
    for born in 0..3 {
        board.add(ping(0, born));
        board.add(ping(1, born));
    }
    assert_eq!(board.pings_of(0), 3);
    assert_eq!(board.pings_of(1), 3);
}

#[test]
fn expired_pings_leave_the_board() {
    let mut board = PingBoard::default();
    board.add(ping(0, 0));
    board.add(ping(0, 4_000));
    board.expire(PING_LIFETIME_MS + 1);
    assert_eq!(board.pings_of(0), 1);
}

#[test]
fn a_ping_follows_its_target_and_stays_put_when_the_target_is_gone() {
    let mut board = PingBoard::default();
    board.add(WorldPing {
        target: Some(7_u32),
        ..ping(0, 0)
    });
    board.follow_targets(|id| (id == 7).then_some([9.0, 8.0, 7.0]));
    assert_eq!(
        board.alive(1).next().map(|ping| ping.point),
        Some([9.0, 8.0, 7.0])
    );
    board.follow_targets(|_| None);
    assert_eq!(
        board.alive(1).next().map(|ping| ping.point),
        Some([9.0, 8.0, 7.0])
    );
}

#[test]
fn one_ping_per_half_second_per_player() {
    let mut rate = PingRateLimit::default();
    assert!(rate.allow(0, 1_000));
    assert!(!rate.allow(0, 1_000 + PING_MIN_GAP_MS - 1));
    assert!(rate.allow(1, 1_100));
    assert!(rate.allow(0, 1_000 + PING_MIN_GAP_MS));
}

#[test]
fn a_refused_ping_does_not_push_the_next_allowed_time_back() {
    let mut rate = PingRateLimit::default();
    assert!(rate.allow(0, 0));
    assert!(!rate.allow(0, 400));
    assert!(rate.allow(0, 500));
}

#[test]
fn the_key_acts_on_the_press_not_on_the_hold() {
    let mut edge = PressEdge::default();
    let seen: Vec<bool> = [false, true, true, true, false, true]
        .into_iter()
        .map(|down| edge.pressed_now(down))
        .collect();
    assert_eq!(seen, vec![false, true, false, false, false, true]);
}

#[test]
fn the_enemy_nearest_the_centre_within_the_radius_is_picked() {
    let picked = pick_ping_target(
        &[
            candidate(1, 1_100.0),
            candidate(2, 980.0),
            candidate(3, 100.0),
        ],
        SCREEN,
        screen_of_x,
        [0.0; 3],
        [0.0, 1.0],
    );
    assert_eq!(picked.target, Some(2));
    assert_eq!(picked.point, [980.0, 0.0, 0.0]);
}

#[test]
fn an_enemy_behind_the_camera_is_ignored() {
    let picked = pick_ping_target(
        &[candidate(1, -960.0)],
        SCREEN,
        screen_of_x,
        [0.0; 3],
        [0.0, 1.0],
    );
    assert_eq!(picked.target, None);
}

#[test]
fn an_enemy_outside_the_radius_is_ignored() {
    let picked = pick_ping_target(
        &[candidate(1, 100.0)],
        SCREEN,
        screen_of_x,
        [0.0; 3],
        [1.0, 0.0],
    );
    assert_eq!(picked.target, None);
}

#[test]
fn with_no_enemy_the_ping_lands_ahead_of_the_player_at_the_players_height() {
    let picked = pick_ping_target::<u32>(&[], SCREEN, screen_of_x, [10.0, 4.0, -2.0], [0.0, 1.0]);
    assert_eq!(picked.target, None);
    assert_eq!(picked.point, [10.0, 4.0, -2.0 + PING_POINT_AHEAD_METRES]);
}

#[test]
fn a_point_that_is_not_finite_or_far_away_is_not_sane() {
    assert!(ping_point_is_sane([1.0, -2.0, 300.0]));
    assert!(!ping_point_is_sane([f32::NAN, 0.0, 0.0]));
    assert!(!ping_point_is_sane([0.0, f32::INFINITY, 0.0]));
    assert!(!ping_point_is_sane([0.0, 0.0, 1.0e9]));
}

#[test]
fn every_slot_has_a_colour_and_the_label_names_the_distance() {
    assert_ne!(ping_slot_colour(0), ping_slot_colour(1));
    assert_eq!(ping_slot_colour(200).len(), 3);
    assert_eq!(ping_label("Mira", 12.4), "Mira \u{b7} 12 m");
}
