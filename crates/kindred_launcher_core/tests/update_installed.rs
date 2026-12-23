use std::cmp::Ordering;

use kindred_launcher_core::update::{
    OwnBuild, compare_build, is_newer, is_own_newer, parse_manifest,
};

use crate::update_support::{ReleaseFile, TOOL_EXE, manifest_with};

fn manifest_of(commit: &str, commit_time: u64) -> kindred_launcher_core::update::Manifest {
    let files = vec![
        ReleaseFile::launcher(b"launcher"),
        ReleaseFile::new(TOOL_EXE, "binary", b"tool"),
    ];
    let text = String::from_utf8(manifest_with(commit, &files, ""))
        .expect("manifest is text")
        .replace(
            r#""commit_time":200"#,
            &format!(r#""commit_time":{commit_time}"#),
        );
    parse_manifest(text.as_bytes()).expect("manifest parses")
}

fn own(commit: &str, installed: Option<&str>) -> OwnBuild {
    OwnBuild {
        commit: commit.to_owned(),
        commit_time: 100,
        installed_commit: installed.map(str::to_owned),
        version: None,
    }
}

#[test]
fn a_release_the_launcher_already_installed_is_not_offered_again() {
    let manifest = manifest_of("bbbbbbb", 200);
    assert!(is_newer(&own("aaaaaaa", None), &manifest));
    assert!(!is_newer(&own("aaaaaaa", Some("bbbbbbb")), &manifest));
    assert!(is_newer(&own("aaaaaaa", Some("ccccccc")), &manifest));
    assert!(!is_newer(&own("bbbbbbb", None), &manifest));
}

#[test]
fn the_build_name_is_the_manifest_version_or_the_short_commit() {
    let manifest = manifest_of("bbbbbbbcccc", 200);
    assert_eq!(manifest.build_name(), "v1.0.0");
    let mut unnamed = manifest;
    unnamed.version = None;
    assert_eq!(unnamed.build_name(), "bbbbbbb");
}

#[test]
fn a_launcher_whose_own_version_is_the_manifest_version_is_current() {
    let manifest = manifest_of("bbbbbbb", 200);
    let mut build = own("aaaaaaa", None);
    build.version = Some("v1.0.0".to_owned());
    assert!(!is_newer(&build, &manifest));
    build.version = Some("v0.9.0".to_owned());
    assert!(is_newer(&build, &manifest));
}

#[test]
fn a_rebuild_of_the_same_commit_with_a_later_version_is_offered_once() {
    let mut manifest = manifest_of("bbbbbbb", 200);
    manifest.version = Some("u1-dev.81".to_owned());
    let mut build = own("bbbbbbb", None);
    build.version = Some("u1-dev.80".to_owned());
    assert!(is_newer(&build, &manifest));
    build.version = Some("u1-dev.81".to_owned());
    assert!(!is_newer(&build, &manifest));
    build.version = Some("u1-dev.82".to_owned());
    assert!(!is_newer(&build, &manifest));
    build.version = Some("u1-dev.9".to_owned());
    assert!(is_newer(&build, &manifest));
}

#[test]
fn the_installed_commit_is_trusted_only_while_versions_are_unknown() {
    let mut manifest = manifest_of("bbbbbbb", 200);
    manifest.version = Some("u1-dev.81".to_owned());
    let mut build = own("aaaaaaa", Some("bbbbbbb"));
    assert!(!is_newer(&build, &manifest));
    build.version = Some("u1-dev.82".to_owned());
    assert!(is_newer(&build, &manifest));
    manifest.version = None;
    assert!(!is_newer(&build, &manifest));
}

#[test]
fn newer_local_commit_time_beats_stale_installed_commit() {
    let manifest = manifest_of("bbbbbbb", 200);
    let mut build = own("ccccccc", Some("bbbbbbb"));
    build.commit_time = 300;
    assert_eq!(compare_build(&build, &manifest), Ordering::Greater);
    assert!(is_own_newer(&build, &manifest));
    assert!(!is_newer(&build, &manifest));
}
