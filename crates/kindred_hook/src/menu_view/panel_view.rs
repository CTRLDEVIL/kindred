mod apply_events;
mod draw_body;
mod draw_input_items;
mod draw_item;
mod panel_frame;
mod panel_layout;
mod panel_window;
mod request_status;
mod slider_scale;
mod view_state;

pub use panel_frame::{DrawnItem, PanelFrame};
pub use panel_layout::PanelLayout;
pub use request_status::RequestStatus;
pub use view_state::PanelView;

const REPLY_TIMEOUT_SECONDS: f64 = 10.0;
const PENDING_NOTE: &str = "working";
const NO_REPLY_NOTE: &str = "no reply";
const FAILED_NOTE: &str = "failed";
const SLIDER_CELLS: u32 = 12;
const TEXT_ITEM_MAX_CHARS: u32 = 512;
const PANEL_WINDOW_NAME: &str = "game panels##kindred";
