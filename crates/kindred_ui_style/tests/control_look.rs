use kindred_ui_style::{
    BarTitleFont, ConsoleStrings, ControlLook, DisplayFace, GameLook, GameMark, KINDRED_THEME,
    LabelMark, LobbyStyle, OPTION_BRANCH_LABEL_LEFT_PX, OPTION_TOP_LABEL_LEFT_PX, OptionNesting,
    Palette, SerifFace, Theme, TitleFace, TitleRule,
};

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
        ControlLook::Editable.switch_ink(&palette, true),
        palette.ink
    );
    assert_eq!(
        ControlLook::Editable.switch_ink(&palette, false),
        palette.ink_muted
    );
    assert_eq!(
        ControlLook::ReadOnly.amount_ink(&palette),
        palette.ink_muted
    );
    assert_eq!(
        ControlLook::Unavailable.label_ink(&palette),
        palette.ink_unavailable
    );
    assert_eq!(ControlLook::ReadOnly.label_ink(&palette), palette.ink);
}

#[test]
fn a_theme_gives_each_listed_game_its_look_and_others_the_neutral_one() {
    const LOOKS: [GameLook; 1] = [GameLook {
        game_id: "listed",
        mark: GameMark::Diamond,
        title_face: TitleFace::Serif,
        title_words: None,
    }];
    let theme = Theme {
        palette: grey_palette(),
        display_face: None,
        text_face: None,
        text_strong_face: None,
        title_extra_letter_spacing_px: 0.0,
        serif_face: SerifFace {
            family_name: "Test Serif",
            bytes: &[],
        },
        art_tint: [255; 4],
        game_looks: &LOOKS,
        control_style: KINDRED_THEME.control_style,
        lobby_style: LobbyStyle::PLAIN,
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

#[test]
fn a_theme_has_a_display_family_only_when_it_sets_a_display_face() {
    let with_face = Theme {
        display_face: Some(DisplayFace {
            family_name: "Test Display",
            bytes: &[],
        }),
        ..KINDRED_THEME
    };
    assert_eq!(with_face.display_family_name(), Some("Test Display"));
    assert_eq!(KINDRED_THEME.display_family_name(), None);
}

#[test]
fn the_kindred_theme_draws_flat_unmarked_sentence_case_controls() {
    let style = KINDRED_THEME.control_style;
    assert_eq!(style.label_mark, LabelMark::None);
    assert_eq!(style.title_rule, TitleRule::Single);
    assert!(!style.shows_shadow());
    assert!(!style.shows_hatching());
    assert_eq!(style.label_text("Play now"), "Play now");
    assert_eq!(style.label_spacing_em(0.32), 0.0);
}

#[test]
fn the_kindred_theme_draws_its_bar_title_in_light_sentence_case() {
    let title = KINDRED_THEME.control_style.bar_title;
    assert_eq!(title.font, BarTitleFont::Light);
    assert_eq!(title.title_text("Kindred"), "Kindred");
    assert_eq!(title.spacing_em, 0.0);
}
