use std::path::{Path, PathBuf};

use kindred_launcher_core::wine_path::{
    expand_tilde, home_text, unix_to_wine_path, wine_to_unix_path,
};

#[cfg(unix)]
#[test]
fn a_unix_path_becomes_a_z_drive_path_and_back() {
    let unix = Path::new("/home/u/games/My Game/game.exe");
    let wine = unix_to_wine_path(unix);
    assert_eq!(wine, "Z:\\home\\u\\games\\My Game\\game.exe");
    assert_eq!(wine_to_unix_path(&wine, None), Some(unix.to_path_buf()));
}

#[cfg(unix)]
#[test]
fn the_c_drive_maps_into_the_prefix_and_needs_one() {
    let prefix = Path::new("/prefixes/one");
    assert_eq!(
        wine_to_unix_path("C:\\users\\steamuser\\x.txt", Some(prefix)),
        Some(PathBuf::from("/prefixes/one/drive_c/users/steamuser/x.txt"))
    );
    assert_eq!(wine_to_unix_path("C:\\x.txt", None), None);
    assert_eq!(wine_to_unix_path("not a wine path", Some(prefix)), None);
}

#[cfg(unix)]
#[test]
fn a_relative_path_is_left_as_it_is() {
    assert_eq!(unix_to_wine_path(Path::new("rel/dir")), "rel/dir");
}

#[test]
fn tilde_expands_only_at_the_start_of_a_path() {
    assert_eq!(expand_tilde("~", "/home/u"), "/home/u");
    assert_eq!(expand_tilde("~/games", "/home/u"), "/home/u/games");
    assert_eq!(
        expand_tilde("~\\games", "C:\\Users\\u"),
        "C:\\Users\\u\\games"
    );
    assert_eq!(expand_tilde("~other/x", "/home/u"), "~other/x");
    assert_eq!(expand_tilde("/a/~/b", "/home/u"), "/a/~/b");
}

#[test]
fn home_text_is_the_users_home() {
    assert_eq!(
        home_text(),
        dirs::home_dir()
            .map(|home| home.to_string_lossy().into_owned())
            .unwrap_or_default()
    );
}
