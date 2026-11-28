use crate::profile::{GAME_DIR_PLACEHOLDER, HOME_PLACEHOLDER};

pub fn expand_path(text: &str, home: &str, game_dir: &str) -> String {
    let with_home = match text.strip_prefix('~') {
        Some(rest) if rest.is_empty() || rest.starts_with(['/', '\\']) => format!("{home}{rest}"),
        _ => text.to_owned(),
    };
    with_home
        .replace(HOME_PLACEHOLDER, home)
        .replace(GAME_DIR_PLACEHOLDER, game_dir)
}
