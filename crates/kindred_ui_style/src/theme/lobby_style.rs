#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CardFrame {
    pub width_px: f32,
    pub colour: [u8; 4],
    pub shadow_offset_px: f32,
    pub shadow_colour: [u8; 4],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeatTabStyle {
    OverlayText,
    FilledTab,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusStyle {
    PlainText,
    OutlinedStamp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveRowStyle {
    MenuBar,
    FramedCard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptionRowStyle {
    OnOffSquares,
    WordsOnRules,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptionMeterStyle {
    BoxedCells,
    HardBlocks,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeatNameFont {
    Light,
    Display,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LobbyHeadingStyle {
    MarkedDoubleRule,
    DisplayWithHeavyRule,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LobbyBarStyle {
    DoubleRuleBar,
    TicketBoxAndBlocks,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LobbyMetrics {
    pub menu_width_px: f32,
    pub columns_gap_px: f32,
    pub card_gap_px: f32,
    pub columns_top_px: f32,
    pub bar_height_px: f32,
    pub columns_to_bar_gap_px: f32,
    pub narrow: NarrowMetrics,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NarrowMetrics {
    pub below_window_width_px: f32,
    pub menu_width_px: f32,
    pub columns_gap_px: f32,
    pub card_gap_px: f32,
    pub name_size_px: f32,
    pub start_width_px: f32,
    pub ticket_width_px: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LobbyStyle {
    pub card_frame: Option<CardFrame>,
    pub card_fill: [u8; 4],
    pub accent: [u8; 4],
    pub seat_tab: SeatTabStyle,
    pub status: StatusStyle,
    pub save_rows: SaveRowStyle,
    pub option_rows: OptionRowStyle,
    pub option_meter: OptionMeterStyle,
    pub seat_name_font: SeatNameFont,
    pub headings: LobbyHeadingStyle,
    pub bar: LobbyBarStyle,
    pub metrics: Option<LobbyMetrics>,
}

impl LobbyMetrics {
    pub fn is_narrow(&self, window_width_px: f32) -> bool {
        window_width_px < self.narrow.below_window_width_px
    }
}

impl LobbyStyle {
    pub const PLAIN: LobbyStyle = LobbyStyle {
        card_frame: None,
        card_fill: [0, 0, 0, 0],
        accent: [0, 0, 0, 0],
        seat_tab: SeatTabStyle::OverlayText,
        status: StatusStyle::PlainText,
        save_rows: SaveRowStyle::MenuBar,
        option_rows: OptionRowStyle::OnOffSquares,
        option_meter: OptionMeterStyle::BoxedCells,
        seat_name_font: SeatNameFont::Light,
        headings: LobbyHeadingStyle::MarkedDoubleRule,
        bar: LobbyBarStyle::DoubleRuleBar,
        metrics: None,
    };

    pub fn frames_cards(&self) -> bool {
        self.card_frame.is_some()
    }
}
