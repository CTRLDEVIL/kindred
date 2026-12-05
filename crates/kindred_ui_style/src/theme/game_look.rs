#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameMark {
    Circle,
    Diamond,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TitleFace {
    Serif,
    SpacedCapitals,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameLook {
    pub game_id: &'static str,
    pub mark: GameMark,
    pub title_face: TitleFace,
    pub title_words: Option<(&'static str, &'static str)>,
}
