use super::{
    BarTitleFont, BarTitleStyle, ConsoleStrings, ControlStyle, DisabledLook, LabelCase, LabelMark,
    LobbyStyle, Palette, SerifFace, ShadowStyle, Theme, TitleRule,
};
use crate::font::SANS_REGULAR_FONT_BYTES;

const AMBER: [u8; 4] = [0xf2, 0xa5, 0x41, 255];
const BLACK: [u8; 4] = [0, 0, 0, 255];
const LIGHT_GREY: [u8; 4] = [0xd2, 0xd2, 0xd2, 255];
const WHITE_WASH: [u8; 3] = [0xd2, 0xd2, 0xd2];
const UNTINTED_ART: [u8; 4] = [255, 255, 255, 255];
const SANS_AS_TITLE_FACE_NAME: &str = "Kindred Sans";

const KINDRED_PALETTE: Palette = Palette {
    ground: BLACK,
    band: grey(0x16),
    ink: LIGHT_GREY,
    ink_muted: grey(0x94),
    ink_unavailable: grey(0x5c),
    ink_on_sand: BLACK,
    ink_muted_on_sand: [0x4a, 0x2f, 0x0a, 255],
    sand: AMBER,
    hard_shadow: grey(0x2e),
    hairline: grey(0x3a),
    hairline_strong: grey(0x5c),
    grid_line: wash(0),
    hatch_line: wash(22),
    hatch_line_dense: wash(44),
    hover_wash: wash(18),
    ready: [0x8f, 0xcf, 0x8f, 255],
    not_ready: [0xe5, 0x73, 0x6b, 255],
    ready_on_sand: [0x1f, 0x4a, 0x1f, 255],
    not_ready_on_sand: [0x7a, 0x1c, 0x14, 255],
    scan_line: [0, 0, 0, 0],
};

const KINDRED_BAR_TITLE_SIZE_PX: f32 = 22.0;

const KINDRED_CONTROL_STYLE: ControlStyle = ControlStyle {
    bar_title: BarTitleStyle {
        font: BarTitleFont::Light,
        case: LabelCase::Sentence,
        spacing_em: 0.0,
        size_px: KINDRED_BAR_TITLE_SIZE_PX,
    },
    label_mark: LabelMark::None,
    shadow: ShadowStyle::None,
    label_case: LabelCase::Sentence,
    disabled_look: DisabledLook::Dimmed,
    title_rule: TitleRule::Single,
    filled_buttons: true,
    corner_radius_px: 0.0,
    border_width_px: 1.0,
    padding_scale: 0.7,
    row_height_scale: 0.85,
};

pub static KINDRED_THEME: Theme = Theme {
    palette: KINDRED_PALETTE,
    display_face: None,
    text_face: None,
    text_strong_face: None,
    title_extra_letter_spacing_px: 0.0,
    serif_face: SerifFace {
        family_name: SANS_AS_TITLE_FACE_NAME,
        bytes: SANS_REGULAR_FONT_BYTES,
    },
    art_tint: UNTINTED_ART,
    game_looks: &[],
    control_style: KINDRED_CONTROL_STYLE,
    lobby_style: LobbyStyle::PLAIN,
    console_strings: ConsoleStrings {
        failed_word: "FAILED",
        lobby_label: "LOBBY",
        lobby_word: "READY",
    },
};

const fn grey(level: u8) -> [u8; 4] {
    [level, level, level, 255]
}

const fn wash(alpha: u8) -> [u8; 4] {
    [WHITE_WASH[0], WHITE_WASH[1], WHITE_WASH[2], alpha]
}
