use kindred_launcher_core::update::{ChangeEntry, ChangeKind, parse_manifest, release_notes_text};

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
