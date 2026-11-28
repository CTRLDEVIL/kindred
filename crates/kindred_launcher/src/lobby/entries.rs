#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seat {
    pub id: u8,
    pub label: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveEntry {
    pub id: u32,
    pub label: String,
    pub detail: String,
    pub seat: Option<u8>,
}
