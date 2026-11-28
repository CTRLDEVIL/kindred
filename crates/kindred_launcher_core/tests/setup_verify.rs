use std::sync::atomic::AtomicBool;
use std::sync::mpsc;

use kindred_launcher_core::setup::{
    ExpectedFile, HashCache, Reporter, SetupError, SetupEvent, VerifySpec, verify_game_files,
};

use crate::scratch::fresh_dir;
use crate::setup_support::sha_of;

const KEY_BYTES: &[u8] = b"key file contents";
const BULK_BYTES: &[u8] = b"bulk data that is never hashed";

fn spec() -> VerifySpec {
    VerifySpec {
        id: "verify".to_owned(),
        title: "Verify".to_owned(),
        version: "1.0".to_owned(),
        files: vec![
            ExpectedFile {
                path: "main.exe".to_owned(),
                size: KEY_BYTES.len() as u64,
                sha256: Some(sha_of(KEY_BYTES)),
            },
            ExpectedFile {
                path: "data/bulk.pak".to_owned(),
                size: BULK_BYTES.len() as u64,
                sha256: None,
            },
        ],
    }
}

fn game_dir(name: &str) -> std::path::PathBuf {
    let dir = fresh_dir(name);
    std::fs::create_dir_all(dir.join("data")).unwrap();
    std::fs::write(dir.join("main.exe"), KEY_BYTES).unwrap();
    std::fs::write(dir.join("data/bulk.pak"), BULK_BYTES).unwrap();
    dir
}

fn verify(dir: &std::path::Path) -> Result<kindred_launcher_core::setup::VerifyReport, SetupError> {
    verify_game_files(
        &spec(),
        dir,
        &dir.join("cache.json"),
        &AtomicBool::new(false),
        &Reporter::silent("verify"),
    )
}

#[test]
fn an_untouched_folder_is_clean() {
    let dir = game_dir("verify_clean");
    assert!(verify(&dir).expect("verifies").is_clean());
}

#[test]
fn reports_missing_resized_and_changed_files() {
    let dir = game_dir("verify_problems");
    std::fs::remove_file(dir.join("data/bulk.pak")).unwrap();
    std::fs::write(dir.join("main.exe"), b"KEY FILE CONTENTS").unwrap();
    let report = verify(&dir).expect("verifies");
    assert_eq!(report.missing, vec!["data/bulk.pak".to_owned()]);
    assert_eq!(report.wrong_hash, vec!["main.exe".to_owned()]);
    assert!(report.summary("1.0").contains("1 missing: data/bulk.pak"));
    std::fs::write(dir.join("main.exe"), b"short").unwrap();
    assert_eq!(
        verify(&dir).expect("verifies").wrong_size,
        vec!["main.exe".to_owned()]
    );
}

#[test]
fn bulk_files_are_checked_by_size_only() {
    let dir = game_dir("verify_bulk");
    std::fs::write(dir.join("data/bulk.pak"), vec![b'x'; BULK_BYTES.len()]).unwrap();
    assert!(verify(&dir).expect("verifies").is_clean());
}

#[test]
fn a_cached_hash_is_reused_until_size_or_mtime_changes() {
    let dir = game_dir("verify_cache");
    let key = dir.join("main.exe");
    assert!(verify(&dir).expect("verifies").is_clean());
    assert!(HashCache::load(&dir.join("cache.json")).has_fresh_entry(&key));
    let mtime = std::fs::metadata(&key).unwrap().modified().unwrap();
    std::fs::write(&key, b"KEY FILE CONTENTS").unwrap();
    let file = std::fs::OpenOptions::new().write(true).open(&key).unwrap();
    file.set_modified(mtime).unwrap();
    drop(file);
    assert!(
        verify(&dir).expect("verifies").is_clean(),
        "same size and mtime reuses the cached hash"
    );
    let later = mtime + std::time::Duration::from_secs(5);
    let file = std::fs::OpenOptions::new().write(true).open(&key).unwrap();
    file.set_modified(later).unwrap();
    drop(file);
    assert_eq!(
        verify(&dir).expect("verifies").wrong_hash,
        vec!["main.exe".to_owned()]
    );
}

#[test]
fn hashing_reports_progress_up_to_the_total() {
    let dir = game_dir("verify_progress");
    let (sender, receiver) = mpsc::channel();
    verify_game_files(
        &spec(),
        &dir,
        &dir.join("cache.json"),
        &AtomicBool::new(false),
        &Reporter::new(sender, "verify"),
    )
    .expect("verifies");
    let last = receiver
        .try_iter()
        .filter_map(|event| match event {
            SetupEvent::Progress { done, total, .. } => Some((done, total)),
            _ => None,
        })
        .last();
    let total = KEY_BYTES.len() as u64;
    assert_eq!(last, Some((total, Some(total))));
}

#[test]
fn cancel_and_unsafe_paths_are_refused() {
    let dir = game_dir("verify_refused");
    let cancelled = verify_game_files(
        &spec(),
        &dir,
        &dir.join("cache.json"),
        &AtomicBool::new(true),
        &Reporter::silent("verify"),
    );
    assert!(matches!(cancelled, Err(SetupError::Cancelled)));
    let mut escaping = spec();
    escaping.files[0].path = "../outside.exe".to_owned();
    let result = verify_game_files(
        &escaping,
        &dir,
        &dir.join("cache.json"),
        &AtomicBool::new(false),
        &Reporter::silent("verify"),
    );
    assert!(matches!(result, Err(SetupError::BadStep { .. })));
}
