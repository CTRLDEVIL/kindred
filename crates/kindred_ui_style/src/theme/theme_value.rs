use super::{
    ConsoleStrings, ControlStyle, DisplayFace, GameLook, GameMark, LobbyStyle, Palette, SerifFace,
    TitleFace,
};

const NEUTRAL_GAME_ID: &str = "";

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub palette: Palette,
    pub serif_face: SerifFace,
    pub display_face: Option<DisplayFace>,
    pub text_face: Option<DisplayFace>,
    pub text_strong_face: Option<DisplayFace>,
    pub title_extra_letter_spacing_px: f32,
    pub art_tint: [u8; 4],
    pub game_looks: &'static [GameLook],
    pub console_strings: ConsoleStrings,
    pub control_style: ControlStyle,
    pub lobby_style: LobbyStyle,
}

impl Theme {
    pub fn display_family_name(&self) -> Option<&'static str> {
        self.display_face.map(|face| face.family_name)
    }

    pub fn look_of(&self, game_id: &str) -> GameLook {
        self.game_looks
            .iter()
            .copied()
            .find(|look| look.game_id == game_id)
            .unwrap_or(GameLook {
                game_id: NEUTRAL_GAME_ID,
                mark: GameMark::Circle,
                title_face: TitleFace::SpacedCapitals,
                title_words: None,
            })
    }
}
