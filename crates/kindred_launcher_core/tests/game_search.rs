use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use kindred_launcher_core::game_search::{SearchLimits, likely_search_roots, search_for_game};

use crate::scratch::fresh_dir;

const MARKER: &str = "game_scarlett_master.exe";

fn place_game(dir: &Path) {
    std::fs::create_dir_all(dir).expect("game dir creates");
    std::fs::write(dir.join(MARKER), b"MZ").expect("marker writes");
}

fn search(roots: &[PathBuf], limits: SearchLimits) -> Vec<PathBuf> {
    search_for_game(roots, &[MARKER], limits, &AtomicBool::new(false)).found
}

#[test]
fn the_folder_holding_the_marker_is_found_below_a_root() {
    let root = fresh_dir("search_found");
    let game = root.join("Games").join("GTA VI");
    place_game(&game);
    std::fs::create_dir_all(root.join("Other").join("Deep")).expect("other dir creates");
    assert_eq!(search(&[root], SearchLimits::default()), vec![game]);
}

#[test]
fn hidden_and_system_folders_are_not_entered() {
    let root = fresh_dir("search_skips");
    place_game(&root.join(".cache").join("game"));
    place_game(&root.join("$Recycle.Bin").join("game"));
    place_game(&root.join("node_modules").join("game"));
    assert!(search(&[root], SearchLimits::default()).is_empty());
}

#[test]
fn the_search_stops_at_its_depth() {
    let root = fresh_dir("search_depth");
    place_game(&root.join("a").join("b").join("c"));
    let shallow = SearchLimits {
        max_depth: 2,
        ..SearchLimits::default()
    };
    assert!(search(std::slice::from_ref(&root), shallow).is_empty());
    let deep = SearchLimits {
        max_depth: 3,
        ..SearchLimits::default()
    };
    assert_eq!(search(&[root], deep).len(), 1);
}

#[test]
fn a_folder_under_two_roots_is_reported_once_and_shallow_finds_come_first() {
    let root = fresh_dir("search_roots");
    let near = root.join("near");
    let far = root.join("x").join("y").join("far");
    place_game(&near);
    place_game(&far);
    let found = search(&[root.join("x"), root.clone()], SearchLimits::default());
    assert_eq!(found, vec![far, near]);
}

#[test]
fn the_search_ends_when_its_time_or_its_count_runs_out() {
    let root = fresh_dir("search_limits");
    for name in ["one", "two", "three"] {
        place_game(&root.join(name));
    }
    let no_time = SearchLimits {
        budget: Duration::ZERO,
        ..SearchLimits::default()
    };
    let outcome = search_for_game(
        std::slice::from_ref(&root),
        &[MARKER],
        no_time,
        &AtomicBool::new(false),
    );
    assert!(outcome.ran_out_of_time);
    assert!(outcome.found.is_empty());
    let two = SearchLimits {
        max_found: 2,
        ..SearchLimits::default()
    };
    assert_eq!(search(std::slice::from_ref(&root), two).len(), 2);
    let cancelled = search_for_game(
        &[root],
        &[MARKER],
        SearchLimits::default(),
        &AtomicBool::new(true),
    );
    assert!(cancelled.cancelled);
}

#[test]
fn the_likely_roots_start_with_the_steam_libraries() {
    let dir = fresh_dir("search_likely_roots");
    let home = dir.join("home");
    let steam = home.join(".steam").join("steam");
    let library = dir.join("library");
    std::fs::create_dir_all(steam.join("steamapps").join("common")).expect("steam creates");
    std::fs::create_dir_all(library.join("steamapps").join("common")).expect("library creates");
    std::fs::create_dir_all(home.join("Games")).expect("games creates");
    std::fs::write(
        steam.join("steamapps").join("libraryfolders.vdf"),
        format!(
            "\"libraryfolders\"\n{{\n\t\"1\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t}}\n}}\n",
            library.display()
        ),
    )
    .expect("library list writes");
    let roots = likely_search_roots(Some(&home), std::slice::from_ref(&steam));
    assert_eq!(roots[0], steam.join("steamapps").join("common"));
    assert_eq!(roots[1], library.join("steamapps").join("common"));
    if !cfg!(windows) {
        assert!(roots.contains(&home.join("Games")));
        assert_eq!(roots.last(), Some(&home));
    }
}
