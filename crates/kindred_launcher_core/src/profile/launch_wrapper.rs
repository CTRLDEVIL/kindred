#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum LaunchWrapper {
    #[default]
    None,
    Umu {
        proton: ProtonChoice,
        game_id: String,
    },
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum ProtonChoice {
    #[default]
    Discover,
    Path(String),
}
