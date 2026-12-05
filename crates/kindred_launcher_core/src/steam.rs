mod detect;
mod discovery;
mod library;
mod running;
mod vdf;

pub use crate::wine_path::home_text;
pub use detect::{detect_game, hide_console_window, read_registry_steam_path, steam_roots};
pub use discovery::{
    GameInstall, candidate_steam_roots, find_game, install_from_game_dir, parse_reg_query_value,
};
pub use library::{library_paths, manifest_install_dir};
pub use running::{
    STEAM_CLIENT_PROCESS_NAMES, refuse_with_steam_field, running_steam_process, steam_process_in,
    steam_running_refusal,
};
pub use vdf::{VdfError, VdfNode, parse_vdf};
