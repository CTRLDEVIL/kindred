use std::path::PathBuf;

use kindred_launcher::link_file::{clear_link, write_link};

use crate::one_game::SOLO_GAME;

fn game_dir(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("kindred_link_file_{test}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir
}

fn config_path(dir: &std::path::Path) -> PathBuf {
    dir.join("solotogether.toml")
}

fn table(dir: &std::path::Path) -> toml::Table {
    toml::from_str(&std::fs::read_to_string(config_path(dir)).expect("config")).expect("toml")
}

#[test]
fn the_link_and_the_name_are_written() {
    let dir = game_dir("written");
    write_link(&SOLO_GAME, &dir, 4321, "Ada").expect("write");
    let written = table(&dir);
    assert_eq!(written["link"].as_integer(), Some(4321));
    assert_eq!(written["name"].as_str(), Some("Ada"));
}

#[test]
fn other_keys_in_the_file_are_kept() {
    let dir = game_dir("kept");
    std::fs::write(config_path(&dir), "volume = 7\n").expect("seed");
    write_link(&SOLO_GAME, &dir, 4321, "Ada").expect("write");
    assert_eq!(table(&dir)["volume"].as_integer(), Some(7));
    clear_link(&SOLO_GAME, &dir).expect("clear");
    let left = table(&dir);
    assert_eq!(left["volume"].as_integer(), Some(7));
    assert!(!left.contains_key("link") && !left.contains_key("name"));
}

#[test]
fn clearing_deletes_a_file_left_empty() {
    let dir = game_dir("empty");
    write_link(&SOLO_GAME, &dir, 4321, "Ada").expect("write");
    clear_link(&SOLO_GAME, &dir).expect("clear");
    assert!(!config_path(&dir).exists());
    clear_link(&SOLO_GAME, &dir).expect("clear a missing file");
}

#[test]
fn a_second_write_replaces_the_port() {
    let dir = game_dir("second");
    write_link(&SOLO_GAME, &dir, 4321, "Ada").expect("write");
    write_link(&SOLO_GAME, &dir, 5555, "Bea").expect("write again");
    let written = table(&dir);
    assert_eq!(written["link"].as_integer(), Some(5555));
    assert_eq!(written["name"].as_str(), Some("Bea"));
}

#[test]
fn a_file_that_is_not_toml_is_left_as_it_was_and_both_calls_fail() {
    let dir = game_dir("not_toml");
    let broken = "volume = [unclosed\n";
    std::fs::write(config_path(&dir), broken).expect("seed");
    assert!(write_link(&SOLO_GAME, &dir, 4321, "Ada").is_err());
    assert_eq!(
        std::fs::read_to_string(config_path(&dir)).expect("read"),
        broken
    );
    assert!(clear_link(&SOLO_GAME, &dir).is_err());
    assert_eq!(
        std::fs::read_to_string(config_path(&dir)).expect("read"),
        broken
    );
}
