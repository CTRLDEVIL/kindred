mod flow;
mod phase;
mod row;
mod search_view;
mod view;
mod words;

pub use flow::SetupFlow;
pub use phase::SetupPhase;
pub use row::{StepRow, StepState};
pub use search_view::draw_game_search;
pub use view::draw_setup_page;
pub use words::step_word;

pub const SET_UP_AND_PLAY_LABEL: &str = "Set up and play";
pub const SKIP_SETUP_LABEL: &str = "Skip setup";
pub const RESUME_LABEL: &str = "Resume";
pub const RETRY_LABEL: &str = "Retry";
pub const CANCEL_LABEL: &str = "Cancel";
pub const VERIFYING_WORD: &str = "Verifying…";
pub const DOWNLOADING_WORD: &str = "Downloading…";
pub const INSTALLING_WORD: &str = "Installing…";
pub const WARMING_UP_WORD: &str = "Warming up…";
