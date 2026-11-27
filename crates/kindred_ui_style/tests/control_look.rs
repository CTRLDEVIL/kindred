use kindred_ui_style::{
    ConsoleStrings, ControlLook, GameLook, GameMark, INK, INK_MUTED, INK_UNAVAILABLE,
    OPTION_BRANCH_LABEL_LEFT_PX, OPTION_TOP_LABEL_LEFT_PX, OptionNesting, Palette, SerifFace,
    Theme, TitleFace,
};

#[test]
fn only_an_editable_switch_that_is_on_is_full_ink() {
    assert_eq!(ControlLook::Editable.switch_ink(true), INK);
    assert_eq!(ControlLook::Editable.switch_ink(false), INK_MUTED);
    assert_eq!(ControlLook::ReadOnly.switch_ink(true), INK_MUTED);
}

#[test]
fn an_unavailable_control_is_grey_whatever_its_state() {
    assert_eq!(ControlLook::Unavailable.switch_ink(true), INK_UNAVAILABLE);
    assert_eq!(ControlLook::Unavailable.amount_ink(), INK_UNAVAILABLE);
    assert_eq!(ControlLook::Unavailable.label_ink(), INK_UNAVAILABLE);
}

#[test]
fn a_read_only_label_stays_readable() {
    assert_eq!(ControlLook::ReadOnly.label_ink(), INK);
    assert_eq!(ControlLook::ReadOnly.amount_ink(), INK_MUTED);
    assert!(!ControlLook::ReadOnly.editable());
}

#[test]
fn nested_options_start_further_right() {
    assert_eq!(OptionNesting::Top.label_left_px(), OPTION_TOP_LABEL_LEFT_PX);
    assert_eq!(
        OptionNesting::LastBranch.label_left_px(),
        OPTION_BRANCH_LABEL_LEFT_PX
    );
    assert!(OptionNesting::Branch.is_nested());
    assert!(!OptionNesting::Top.is_nested());
}

fn grey_palette() -> Palette {
    let shade = |value: u8| [value, value, value, 255];
    Palette {
        ground: shade(1),
        band: shade(2),
        ink: shade(3),
        ink_muted: shade(4),
        ink_unavailable: shade(5),
        ink_on_sand: shade(6),
        ink_muted_on_sand: shade(7),
        sand: shade(8),
        hard_shadow: shade(9),
        hairline: shade(10),
        hairline_strong: shade(11),
        grid_line: shade(12),
        hatch_line: shade(13),
        hatch_line_dense: shade(14),
        hover_wash: shade(15),
        ready: shade(16),
        not_ready: shade(17),
        ready_on_sand: shade(18),
        not_ready_on_sand: shade(19),
        scan_line: shade(20),
    }
}

#[test]
fn a_control_reads_its_inks_from_the_palette_it_is_given() {
    let palette = grey_palette();
    assert_eq!(
        ControlLook::Editable.switch_ink_in(&palette, true),
        palette.ink
    );
    assert_eq!(
        ControlLook::Editable.switch_ink_in(&palette, false),
        palette.ink_muted
    );
    assert_eq!(
        ControlLook::ReadOnly.amount_ink_in(&palette),
        palette.ink_muted
    );
    assert_eq!(
        ControlLook::Unavailable.label_ink_in(&palette),
        palette.ink_unavailable
    );
    assert_eq!(ControlLook::ReadOnly.label_ink_in(&palette), palette.ink);
}

#[test]
fn a_theme_gives_each_listed_game_its_look_and_others_the_neutral_one() {
    const LOOKS: [GameLook; 1] = [GameLook {
        game_id: "listed",
        mark: GameMark::Diamond,
        title_face: TitleFace::Serif,
    }];
    let theme = Theme {
        palette: grey_palette(),
        serif_face: SerifFace {
            family_name: "Test Serif",
            bytes: &[],
        },
        art_tint: [255; 4],
        game_looks: &LOOKS,
        console_strings: ConsoleStrings {
            failed_word: "FAILED",
            lobby_label: "LOBBY",
            lobby_word: "READY",
        },
    };
    assert_eq!(theme.look_of("listed").mark, GameMark::Diamond);
    assert_eq!(theme.look_of("other").mark, GameMark::Circle);
    assert_eq!(theme.look_of("other").title_face, TitleFace::SpacedCapitals);
}
