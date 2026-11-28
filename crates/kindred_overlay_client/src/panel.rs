mod game_message;
mod panel_handle;

pub use game_message::*;
pub use panel_handle::*;

const INITIAL_RECV_BUFFER_BYTES: usize = 4096;
const RECV_GROW_ATTEMPTS: usize = 3;
