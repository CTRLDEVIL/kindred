use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use kindred_launcher_core::install::{refresh_shadow_folder, sha256_file};
use kindred_launcher_core::profile::ShadowSpec;

use crate::scratch::fresh_dir;

const SPEC: ShadowSpec = ShadowSpec {
    replaced_files: &["game.exe", "steam_api.dll"],
    writable_dirs: &["players"],
};

struct Tree {
    install: PathBuf,
    shadow: PathBuf,
    replacements: PathBuf,
}

fn tree(name: &str) -> Tree {
    let root = fresh_dir(name);
    let install = root.join("install");
    fs::create_dir_all(install.join("zone")).unwrap();
    fs::create_dir_all(install.join("players")).unwrap();
    fs::write(install.join("game.exe"), b"original exe").unwrap();
    fs::write(install.join("steam_api.dll"), b"original api").unwrap();
    fs::write(install.join("data.pak"), b"data").unwrap();
    fs::write(install.join("zone/a.ff"), b"fast file").unwrap();
    fs::write(install.join("players/profile.cfg"), b"seed").unwrap();
    let replacements = root.join("replacements");
    fs::create_dir_all(&replacements).unwrap();
    fs::write(replacements.join("game.exe"), b"modded exe").unwrap();
    fs::write(replacements.join("steam_api.dll"), b"stand-in api").unwrap();
    Tree {
        install,
        shadow: root.join("shadow"),
        replacements,
    }
}

fn refresh(tree: &Tree) {
    refresh_shadow_folder(&tree.install, &tree.shadow, &SPEC, &tree.replacements).unwrap();
}

fn is_link(path: &Path) -> bool {
    fs::symlink_metadata(path).unwrap().is_symlink()
}

fn snapshot(dir: &Path) -> Vec<(PathBuf, SystemTime, Option<String>)> {
    let mut found = Vec::new();
    let mut pending = vec![dir.to_owned()];
    while let Some(current) = pending.pop() {
        let meta = fs::metadata(&current).unwrap();
        let hash = meta.is_file().then(|| sha256_file(&current).unwrap());
        found.push((current.clone(), meta.modified().unwrap(), hash));
        if meta.is_dir() {
            for entry in fs::read_dir(&current).unwrap() {
                pending.push(entry.unwrap().path());
            }
        }
    }
    found.sort();
    found
}

#[test]
fn game_data_is_linked_into_the_install() {
    let tree = tree("shadow_links");
    refresh(&tree);
    assert!(is_link(&tree.shadow.join("data.pak")));
    assert!(is_link(&tree.shadow.join("zone")));
    assert_eq!(
        fs::read(tree.shadow.join("zone/a.ff")).unwrap(),
        b"fast file"
    );
}

#[test]
fn replaced_files_are_real_copies_of_the_replacements() {
    let tree = tree("shadow_replaced");
    refresh(&tree);
    for (name, content) in [
        ("game.exe", &b"modded exe"[..]),
        ("steam_api.dll", b"stand-in api"),
    ] {
        let path = tree.shadow.join(name);
        assert!(!is_link(&path));
        assert_eq!(fs::read(&path).unwrap(), content);
    }
    assert_eq!(
        fs::read(tree.install.join("game.exe")).unwrap(),
        b"original exe"
    );
}

#[test]
fn writable_dirs_are_real_and_seeded_from_the_install_once() {
    let tree = tree("shadow_writable");
    refresh(&tree);
    let players = tree.shadow.join("players");
    assert!(!is_link(&players));
    assert_eq!(fs::read(players.join("profile.cfg")).unwrap(), b"seed");

    fs::write(players.join("profile.cfg"), b"changed in the shadow").unwrap();
    fs::write(players.join("new.cfg"), b"new").unwrap();
    fs::write(tree.install.join("players/profile.cfg"), b"install changed").unwrap();
    refresh(&tree);
    assert_eq!(
        fs::read(players.join("profile.cfg")).unwrap(),
        b"changed in the shadow"
    );
    assert_eq!(fs::read(players.join("new.cfg")).unwrap(), b"new");
    assert_eq!(
        fs::read(tree.install.join("players/profile.cfg")).unwrap(),
        b"install changed"
    );
    assert!(!tree.install.join("players/new.cfg").exists());
}

#[test]
fn a_refresh_after_an_install_update_follows_the_new_install() {
    let tree = tree("shadow_update");
    refresh(&tree);
    fs::remove_file(tree.install.join("data.pak")).unwrap();
    fs::write(tree.install.join("extra.pak"), b"extra").unwrap();
    fs::write(tree.replacements.join("game.exe"), b"modded exe v2").unwrap();
    refresh(&tree);
    assert!(fs::symlink_metadata(tree.shadow.join("data.pak")).is_err());
    assert!(is_link(&tree.shadow.join("extra.pak")));
    assert_eq!(
        fs::read(tree.shadow.join("game.exe")).unwrap(),
        b"modded exe v2"
    );
    assert_eq!(
        fs::read(tree.install.join("game.exe")).unwrap(),
        b"original exe"
    );
}

#[test]
fn a_refresh_with_nothing_changed_changes_nothing() {
    let tree = tree("shadow_idempotent");
    refresh(&tree);
    let before = snapshot(&tree.shadow);
    refresh(&tree);
    assert_eq!(snapshot(&tree.shadow), before);
}

#[test]
#[cfg(unix)]
fn a_replaced_file_that_was_once_a_link_is_never_written_through() {
    let tree = tree("shadow_through_link");
    std::os::unix::fs::symlink(tree.install.join("game.exe"), {
        fs::create_dir_all(&tree.shadow).unwrap();
        tree.shadow.join("game.exe")
    })
    .unwrap();
    refresh(&tree);
    assert!(!is_link(&tree.shadow.join("game.exe")));
    assert_eq!(
        fs::read(tree.install.join("game.exe")).unwrap(),
        b"original exe"
    );
}

#[test]
fn the_install_is_left_untouched() {
    let tree = tree("shadow_install_untouched");
    let before = snapshot(&tree.install);
    refresh(&tree);
    fs::write(tree.shadow.join("players/profile.cfg"), b"edited").unwrap();
    refresh(&tree);
    assert_eq!(snapshot(&tree.install), before);
}

#[cfg(unix)]
#[test]
fn a_link_loop_in_a_writable_dir_is_skipped_and_seeding_finishes() {
    let tree = tree("shadow-link-loop");
    std::os::unix::fs::symlink(&tree.install, tree.install.join("players/loop")).unwrap();
    std::os::unix::fs::symlink("nowhere", tree.install.join("players/dangling")).unwrap();
    refresh(&tree);
    assert!(tree.shadow.join("players/profile.cfg").is_file());
    assert!(fs::symlink_metadata(tree.shadow.join("players/loop")).is_err());
    assert!(!tree.shadow.join("players.seeding").exists());
}

#[test]
fn a_missing_replacement_error_names_its_path() {
    let tree = tree("shadow-missing-replacement");
    fs::remove_file(tree.replacements.join("game.exe")).unwrap();
    let error =
        refresh_shadow_folder(&tree.install, &tree.shadow, &SPEC, &tree.replacements).unwrap_err();
    assert!(error.to_string().contains("game.exe"));
}
