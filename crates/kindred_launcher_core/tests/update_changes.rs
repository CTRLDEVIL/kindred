use kindred_launcher_core::update::{
    ChangeEntry, ChangeKind, ChangelogItem, ChangelogSection, parse_manifest, release_notes_text,
};

fn manifest_with_changes(extra: &str) -> Vec<u8> {
    format!(r#"{{"channel":"release","commit":"abc1234","version":"v1.0.0"{extra},"files":[]}}"#)
        .into_bytes()
}

#[test]
fn a_manifest_without_changes_still_parses_and_lists_nothing() {
    let manifest = parse_manifest(&manifest_with_changes("")).expect("parses");
    assert!(manifest.whats_new().is_empty());
}

#[test]
fn each_change_has_a_kind_a_text_and_an_optional_link() {
    let manifest = parse_manifest(&manifest_with_changes(
        r#","changes_schema":1,"changes":[
            {"kind":"feature","text":"Free  roam\nmode","link":"https://example.invalid/1"},
            {"kind":"fix","text":"Guests stay connected"},
            {"kind":"perf","text":"Faster warm-up"},
            {"kind":"shiny","text":"An unknown kind"}]"#,
    ))
    .expect("parses");
    assert_eq!(
        manifest.whats_new(),
        [
            ChangeEntry {
                kind: ChangeKind::Feature,
                text: "Free roam mode".to_owned(),
                link: Some("https://example.invalid/1".to_owned()),
            },
            ChangeEntry {
                kind: ChangeKind::Fix,
                text: "Guests stay connected".to_owned(),
                link: None,
            },
            ChangeEntry {
                kind: ChangeKind::Perf,
                text: "Faster warm-up".to_owned(),
                link: None,
            },
            ChangeEntry {
                kind: ChangeKind::Other,
                text: "An unknown kind".to_owned(),
                link: None,
            },
        ]
    );
}

#[test]
fn a_bad_change_entry_is_dropped_without_failing_the_update() {
    let manifest = parse_manifest(&manifest_with_changes(
        r#","changes":[
            {"kind":"fix"},
            {"kind":"fix","text":"   "},
            {"kind":"fix","text":"Kept","link":"javascript:alert(1)"},
            42]"#,
    ))
    .expect("parses");
    assert_eq!(
        manifest.whats_new(),
        [ChangeEntry {
            kind: ChangeKind::Fix,
            text: "Kept".to_owned(),
            link: None,
        }]
    );
}

#[test]
fn changes_in_a_newer_schema_are_not_shown() {
    let manifest = parse_manifest(&manifest_with_changes(
        r#","changes_schema":2,"changes":[{"kind":"fix","text":"Later"}]"#,
    ))
    .expect("parses");
    assert!(manifest.whats_new().is_empty());
}

#[test]
fn release_notes_without_changes_say_so() {
    assert_eq!(
        release_notes_text(None, &[]),
        "## What's new\n\nNo listed changes.\n"
    );
}

#[test]
fn the_changes_of_an_update_are_kept_for_after_the_restart() {
    use kindred_launcher_core::update::{UpdatePlan, WhatsNew};

    let dir = crate::scratch::fresh_dir("whats_new");
    assert_eq!(WhatsNew::load_from(&dir), None);
    let manifest = parse_manifest(&manifest_with_changes(
        r#","changes":[{"kind":"fix","text":"Guests stay connected"}]"#,
    ))
    .expect("parses");
    let update = kindred_launcher_core::update::AvailableUpdate {
        plan: UpdatePlan {
            launcher: kindred_launcher_core::update::ManifestFile {
                name: "launcher".to_owned(),
                kind: kindred_launcher_core::update::FileKind::Launcher,
                game: None,
                platform: "linux".to_owned(),
                size: 0,
                sha256: String::new(),
            },
            hooks: Vec::new(),
            game_files: Vec::new(),
        },
        manifest,
        base_url: String::new(),
        user_agent: String::new(),
    };
    let whats_new = WhatsNew::of_update(&update);
    whats_new.save_in(&dir).expect("saves");
    let loaded = WhatsNew::load_from(&dir).expect("loads");
    assert_eq!(loaded, whats_new);
    assert_eq!(loaded.title(), "What's new in v1.0.0");
    assert_eq!(loaded.changes.len(), 1);
}

#[test]
fn changelog_string_parses_sections_bullets_and_plain_lines() {
    let manifest = parse_manifest(&manifest_with_changes(
        r###","changelog":"## Highlights\n- Faster  patcher\n* Fixed crash\n\u2022 Lower memory\n\nPlain summary line\n\n### Empty Section\n\n### Networking\n- Lower ping""###,
    ))
    .expect("parses");
    assert_eq!(
        manifest.changelog_sections(),
        vec![
            ChangelogSection {
                heading: Some("Highlights".to_owned()),
                items: vec![
                    ChangelogItem {
                        text: "Faster patcher".to_owned(),
                        link: None,
                        bullet: true,
                    },
                    ChangelogItem {
                        text: "Fixed crash".to_owned(),
                        link: None,
                        bullet: true,
                    },
                    ChangelogItem {
                        text: "Lower memory".to_owned(),
                        link: None,
                        bullet: true,
                    },
                    ChangelogItem {
                        text: "Plain summary line".to_owned(),
                        link: None,
                        bullet: false,
                    },
                ],
            },
            ChangelogSection {
                heading: Some("Networking".to_owned()),
                items: vec![ChangelogItem {
                    text: "Lower ping".to_owned(),
                    link: None,
                    bullet: true,
                }],
            },
        ]
    );
}

#[test]
fn changelog_array_and_bad_values_are_handled_leniently() {
    let array_manifest = parse_manifest(&manifest_with_changes(
        r###","changelog":["## Fixed","- Hang on exit",42,"Plain line"]"###,
    ))
    .expect("parses");
    assert_eq!(
        array_manifest.changelog_sections(),
        vec![ChangelogSection {
            heading: Some("Fixed".to_owned()),
            items: vec![
                ChangelogItem {
                    text: "Hang on exit".to_owned(),
                    link: None,
                    bullet: true,
                },
                ChangelogItem {
                    text: "Plain line".to_owned(),
                    link: None,
                    bullet: false,
                },
            ],
        }]
    );

    let bad_manifest = parse_manifest(&manifest_with_changes(
        r#","changelog":123,"changes":[{"kind":"fix","text":"Fallback kept"}]"#,
    ))
    .expect("parses");
    assert_eq!(bad_manifest.changelog, None);
    assert_eq!(
        bad_manifest.changelog_sections(),
        vec![ChangelogSection {
            heading: Some("Fixed".to_owned()),
            items: vec![ChangelogItem {
                text: "Fallback kept".to_owned(),
                link: None,
                bullet: true,
            }],
        }]
    );
}

#[test]
fn changelog_takes_precedence_over_changes_when_both_exist() {
    let manifest = parse_manifest(&manifest_with_changes(
        r###","changes_schema":1,"changes":[{"kind":"fix","text":"Legacy entry"}],"changelog":"## Release\n- Primary entry""###,
    ))
    .expect("parses");
    assert_eq!(
        manifest.changelog_sections(),
        vec![ChangelogSection {
            heading: Some("Release".to_owned()),
            items: vec![ChangelogItem {
                text: "Primary entry".to_owned(),
                link: None,
                bullet: true,
            }],
        }]
    );
}

#[test]
fn whats_new_saves_changelog_and_loads_legacy_files_without_it() {
    use kindred_launcher_core::update::{WHATS_NEW_FILE_NAME, WhatsNew};

    let dir = crate::scratch::fresh_dir("whats_new_changelog");
    let legacy = br#"{"version":"u3","commit":"abc1234","changes":[{"kind":"feature","text":"Old format"}]}"#;
    std::fs::write(dir.join(WHATS_NEW_FILE_NAME), legacy).expect("writes legacy");
    let loaded = WhatsNew::load_from(&dir).expect("loads legacy");
    assert_eq!(loaded.changelog, None);
    assert_eq!(loaded.sections().len(), 1);
    assert_eq!(loaded.sections()[0].heading.as_deref(), Some("New"));

    let with_changelog = WhatsNew {
        version: Some("u4".to_owned()),
        commit: "def567890".to_owned(),
        changes: Vec::new(),
        changelog: Some("## UI\n- Scrollable changelog panel".to_owned()),
    };
    with_changelog.save_in(&dir).expect("saves");
    let reloaded = WhatsNew::load_from(&dir).expect("reloads");
    assert_eq!(reloaded, with_changelog);
    assert_eq!(reloaded.build_name(), "u4");
    assert!(!reloaded.is_empty());
}
