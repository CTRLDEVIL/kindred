use imgui::Key;
use kindred_hook::overlay_input::{
    CursorBackend, CursorPolicy, OverlayHotkey, ScreenRect, XinputGamepad, XinputState, neutralize,
    set_xinput_muted, xinput_is_muted,
};

const SCREEN: ScreenRect = ScreenRect {
    left: 0,
    top: 0,
    right: 1920,
    bottom: 1080,
};
const GAME_CLIP: ScreenRect = ScreenRect {
    left: 100,
    top: 100,
    right: 740,
    bottom: 580,
};

struct FakeCursor {
    clip: Option<ScreenRect>,
    display_count: i32,
}

impl CursorBackend for FakeCursor {
    fn clip_rect(&mut self) -> Option<ScreenRect> {
        self.clip
    }

    fn set_clip(&mut self, rect: Option<ScreenRect>) {
        self.clip = rect;
    }

    fn show_cursor(&mut self, show: bool) -> i32 {
        self.display_count += if show { 1 } else { -1 };
        self.display_count
    }
}

#[test]
fn every_supported_hotkey_name_parses_to_its_key() {
    let expected = [
        ("F1", Key::F1),
        ("f4", Key::F4),
        ("F12", Key::F12),
        ("Insert", Key::Insert),
        ("home", Key::Home),
        ("End", Key::End),
        ("PageUp", Key::PageUp),
        ("PageDown", Key::PageDown),
        ("PAUSE", Key::Pause),
        ("Tilde", Key::GraveAccent),
    ];
    for (name, key) in expected {
        assert_eq!(OverlayHotkey::parse(name).unwrap().key(), key, "{name}");
    }
}

#[test]
fn unknown_hotkeys_fail_and_the_default_is_insert() {
    assert!(OverlayHotkey::parse("F13").is_err());
    assert!(OverlayHotkey::parse("").is_err());
    assert!(OverlayHotkey::parse("Space").is_err());
    assert_eq!(OverlayHotkey::default().key(), Key::Insert);
    assert_eq!(OverlayHotkey::parse("F4").unwrap().name(), "F4");
}

#[test]
fn opening_releases_the_clip_and_shows_the_cursor_and_closing_restores_both() {
    let mut cursor = FakeCursor {
        clip: Some(GAME_CLIP),
        display_count: -1,
    };
    let mut policy = CursorPolicy::default();
    policy.open(&mut cursor);
    assert!(policy.is_open());
    assert_eq!(cursor.clip, None);
    assert!(cursor.display_count >= 0);
    policy.close(&mut cursor);
    assert!(!policy.is_open());
    assert_eq!(cursor.clip, Some(GAME_CLIP));
    assert_eq!(cursor.display_count, -1);
}

#[test]
fn an_already_visible_cursor_is_left_at_its_count() {
    let mut cursor = FakeCursor {
        clip: Some(SCREEN),
        display_count: 0,
    };
    let mut policy = CursorPolicy::default();
    policy.open(&mut cursor);
    policy.close(&mut cursor);
    assert_eq!(cursor.display_count, 0);
    assert_eq!(cursor.clip, Some(SCREEN));
}

#[test]
fn opening_twice_keeps_the_first_saved_state() {
    let mut cursor = FakeCursor {
        clip: Some(GAME_CLIP),
        display_count: -1,
    };
    let mut policy = CursorPolicy::default();
    policy.open(&mut cursor);
    policy.open(&mut cursor);
    policy.close(&mut cursor);
    assert_eq!(cursor.clip, Some(GAME_CLIP));
    assert_eq!(cursor.display_count, -1);
}

#[test]
fn a_game_that_reclips_while_open_is_released_again() {
    let mut cursor = FakeCursor {
        clip: Some(GAME_CLIP),
        display_count: -1,
    };
    let mut policy = CursorPolicy::default();
    policy.keep_released(&mut cursor);
    assert_eq!(cursor.clip, Some(GAME_CLIP));
    policy.open(&mut cursor);
    cursor.clip = Some(GAME_CLIP);
    policy.keep_released(&mut cursor);
    assert_eq!(cursor.clip, None);
}

#[test]
fn closing_without_opening_changes_nothing() {
    let mut cursor = FakeCursor {
        clip: Some(GAME_CLIP),
        display_count: -1,
    };
    CursorPolicy::default().close(&mut cursor);
    assert_eq!(cursor.clip, Some(GAME_CLIP));
    assert_eq!(cursor.display_count, -1);
}

#[test]
fn neutral_state_keeps_the_packet_number_and_zeroes_every_input() {
    let mut state = XinputState {
        packet_number: 41,
        gamepad: XinputGamepad {
            buttons: 0xF3FF,
            left_trigger: 255,
            right_trigger: 200,
            thumb_left_x: 32767,
            thumb_left_y: -32768,
            thumb_right_x: 1200,
            thumb_right_y: -1200,
        },
    };
    neutralize(&mut state);
    assert_eq!(state.packet_number, 41);
    assert_eq!(state.gamepad, XinputGamepad::default());
}

#[test]
fn the_xinput_mute_flag_is_off_until_set() {
    assert!(!xinput_is_muted());
    set_xinput_muted(true);
    assert!(xinput_is_muted());
    set_xinput_muted(false);
    assert!(!xinput_is_muted());
}
