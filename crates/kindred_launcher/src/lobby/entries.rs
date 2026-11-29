use kindred_launcher_core::banner_art::SeatFocus;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seat {
    pub id: u8,
    pub label: &'static str,
    pub character_id: &'static str,
    pub focus: SeatFocus,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveEntry {
    pub id: u32,
    pub label: String,
    pub detail: String,
    pub seat: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LobbyOption {
    pub label: String,
    pub on: bool,
    pub nested: bool,
}
