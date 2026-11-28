use std::sync::atomic::AtomicBool;

use kindred_launcher_core::setup::{
    DirReleaseSource, ReleaseSpec, Reporter, SetupError, install_release, release_is_installed,
};
use kindred_launcher_core::update::{FileKind, parse_manifest};

use crate::scratch::fresh_dir;
use crate::setup_support::{
    TEST_PLATFORM, context_in, manifest_json, public_key_hex, write_signed_release, zip_bytes,
};

const BINARY: &[u8] = b"victory binary";
const SOURCE: &[u8] = b"gpl source tarball";
const OTHER_PLATFORM_BINARY: &[u8] = b"linux binary";

fn spec(seed: u8) -> ReleaseSpec {
    ReleaseSpec {
        id: "install-victory".to_owned(),
        title: "Victory".to_owned(),
        manifest_url: "https://example.invalid/victory/manifest.json".to_owned(),
        public_key_hex: public_key_hex(seed),
        platform: TEST_PLATFORM.to_owned(),
        install_dir: "victory".to_owned(),
        unpack_zip_binaries: false,
    }
}

fn files() -> Vec<(&'static str, &'static str, &'static str, &'static [u8])> {
    vec![
        ("victory.exe", "binary", TEST_PLATFORM, BINARY),
        ("victory-linux", "binary", "linux", OTHER_PLATFORM_BINARY),
        ("victory-src.tar.gz", "source", "any", SOURCE),
    ]
}

fn install(
    dir: &std::path::Path,
    spec: &ReleaseSpec,
) -> Result<kindred_launcher_core::setup::ReleaseOutcome, SetupError> {
    install_release(
        spec,
        &DirReleaseSource::new(&dir.join("release")),
        &context_in(dir),
        &AtomicBool::new(false),
        &Reporter::silent("install-victory"),
    )
}

#[test]
fn installs_the_platform_binary_and_the_source_and_skips_the_rest() {
    let dir = fresh_dir("release_install");
    write_signed_release(&dir.join("release"), 7, "1.2.3", &files());
    let outcome = install(&dir, &spec(7)).expect("installs");
    assert_eq!(outcome.version.as_deref(), Some("1.2.3"));
    assert_eq!(outcome.installed, vec!["victory.exe", "victory-src.tar.gz"]);
    let target = dir.join("work/tools/victory");
    assert_eq!(std::fs::read(target.join("victory.exe")).unwrap(), BINARY);
    assert_eq!(
        std::fs::read(target.join("victory-src.tar.gz")).unwrap(),
        SOURCE
    );
    assert!(!target.join("victory-linux").exists());
}

#[test]
fn a_second_run_changes_nothing_and_a_damaged_file_is_replaced() {
    let dir = fresh_dir("release_idempotent");
    write_signed_release(&dir.join("release"), 7, "1.2.3", &files());
    install(&dir, &spec(7)).expect("installs");
    let again = install(&dir, &spec(7)).expect("installs again");
    assert!(again.installed.is_empty());
    assert_eq!(again.unchanged, vec!["victory.exe", "victory-src.tar.gz"]);
    let binary = dir.join("work/tools/victory/victory.exe");
    std::fs::write(&binary, b"tampered binary").unwrap();
    let repaired = install(&dir, &spec(7)).expect("repairs");
    assert_eq!(repaired.installed, vec!["victory.exe"]);
    assert_eq!(std::fs::read(&binary).unwrap(), BINARY);
}

#[test]
fn the_cheap_check_notices_a_missing_or_changed_file() {
    let dir = fresh_dir("release_cheap_check");
    write_signed_release(&dir.join("release"), 7, "1.2.3", &files());
    let context = context_in(&dir);
    let cancel = AtomicBool::new(false);
    assert!(!release_is_installed(&spec(7), &context, &cancel));
    install(&dir, &spec(7)).expect("installs");
    assert!(release_is_installed(&spec(7), &context, &cancel));
    assert!(!release_is_installed(&spec(8), &context, &cancel));
    std::fs::remove_file(dir.join("work/tools/victory/victory.exe")).unwrap();
    assert!(!release_is_installed(&spec(7), &context, &cancel));
}

#[test]
fn refuses_a_manifest_signed_with_another_key() {
    let dir = fresh_dir("release_bad_key");
    write_signed_release(&dir.join("release"), 9, "1.0.0", &files());
    let result = install(&dir, &spec(7));
    assert!(matches!(result, Err(SetupError::Release(_))), "{result:?}");
    assert!(!dir.join("work/tools/victory/victory.exe").exists());
}

#[test]
fn refuses_a_tampered_manifest() {
    let dir = fresh_dir("release_tampered");
    write_signed_release(&dir.join("release"), 7, "1.0.0", &files());
    let manifest = std::fs::read_to_string(dir.join("release/manifest.json")).unwrap();
    std::fs::write(
        dir.join("release/manifest.json"),
        manifest.replace("1.0.0", "9.9.9"),
    )
    .unwrap();
    assert!(matches!(
        install(&dir, &spec(7)),
        Err(SetupError::Release(_))
    ));
}

#[test]
fn refuses_a_file_that_does_not_match_its_manifest_entry() {
    let dir = fresh_dir("release_bad_file");
    write_signed_release(&dir.join("release"), 7, "1.0.0", &files());
    std::fs::write(dir.join("release/victory.exe"), b"victory binarX").unwrap();
    let result = install(&dir, &spec(7));
    assert!(matches!(result, Err(SetupError::Release(_))), "{result:?}");
    assert!(!dir.join("work/tools/victory/victory.exe").exists());
}

#[test]
fn a_release_without_a_binary_for_the_platform_is_refused() {
    let dir = fresh_dir("release_no_binary");
    write_signed_release(
        &dir.join("release"),
        7,
        "1.0.0",
        &[("victory-linux", "binary", "linux", OTHER_PLATFORM_BINARY)],
    );
    assert!(matches!(
        install(&dir, &spec(7)),
        Err(SetupError::Release(_))
    ));
}

#[test]
fn an_unsafe_install_dir_is_refused() {
    let dir = fresh_dir("release_unsafe_dir");
    write_signed_release(&dir.join("release"), 7, "1.0.0", &files());
    let mut escaping = spec(7);
    escaping.install_dir = "../outside".to_owned();
    assert!(matches!(
        install(&dir, &escaping),
        Err(SetupError::BadStep { .. })
    ));
}

#[test]
fn a_zip_binary_is_unpacked_when_the_spec_asks_for_it() {
    let dir = fresh_dir("release_unpack");
    let archive = zip_bytes(&[("victory.exe", BINARY), ("lib/helper.dll", b"helper")]);
    write_signed_release(
        &dir.join("release"),
        7,
        "2.0.0",
        &[("victory.zip", "binary", TEST_PLATFORM, &archive)],
    );
    let mut unpacking = spec(7);
    unpacking.unpack_zip_binaries = true;
    install(&dir, &unpacking).expect("installs");
    let target = dir.join("work/tools/victory");
    assert_eq!(std::fs::read(target.join("victory.exe")).unwrap(), BINARY);
    assert_eq!(
        std::fs::read(target.join("lib/helper.dll")).unwrap(),
        b"helper"
    );
    assert!(!target.join("victory.zip").exists());
    assert!(
        install(&dir, &unpacking)
            .expect("again")
            .installed
            .is_empty()
    );
}

#[test]
fn the_manifest_accepts_a_version_and_the_new_kinds_and_old_manifests_still_parse() {
    let manifest = parse_manifest(&manifest_json("3.1.0", &files())).expect("parses");
    assert_eq!(manifest.version.as_deref(), Some("3.1.0"));
    assert_eq!(manifest.files[0].kind, FileKind::Binary);
    assert_eq!(manifest.files[2].kind, FileKind::Source);
    let old = br#"{"channel":"stable","commit":"abc","files":[{"name":"a.exe","kind":"launcher","platform":"windows","size":1,"sha256":"00"}]}"#;
    let parsed = parse_manifest(old).expect("old manifest parses");
    assert_eq!(parsed.version, None);
    assert_eq!(parsed.files[0].kind, FileKind::Launcher);
}
