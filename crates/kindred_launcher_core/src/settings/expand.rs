use crate::profile::{GAME_DIR_PLACEHOLDER, HOME_PLACEHOLDER};
use crate::wine_path::expand_tilde;

pub fn expand_path(text: &str, home: &str, game_dir: &str) -> String {
    let with_home = expand_tilde(text, home);
    with_home
        .replace(HOME_PLACEHOLDER, home)
        .replace(GAME_DIR_PLACEHOLDER, game_dir)
}
