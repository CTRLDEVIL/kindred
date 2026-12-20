use std::fs;

use kindred_launcher_core::update::{FileKind, parse_manifest, verify_manifest_signature};
use kindred_release::cli::run;
use kindred_release::key::{decode_hex, encode_hex};
use sha2::{Digest, Sha256};

use crate::scratch::fresh_dir;

const MANIFEST: &[u8] = br#"{"channel":"release","commit":"abc","version":"1.0.0","files":[{"name":"victory.exe","kind":"binary","platform":"windows","size":3,"sha256":"00"}]}"#;

fn arguments(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|part| (*part).to_owned()).collect()
}

#[test]
fn keygen_prints_only_the_public_key_and_writes_a_private_seed() {
    let dir = fresh_dir("keygen");
    let key_file = dir.join("release.key");
    let printed = run(&arguments(&["keygen", "--out", key_file.to_str().unwrap()])).unwrap();
    let seed_text = fs::read_to_string(&key_file).unwrap();
    assert_eq!(printed.len(), 64);
    assert!(!printed.contains(seed_text.trim()));
    assert_eq!(decode_hex(seed_text.trim()).unwrap().len(), 32);
}

#[cfg(unix)]
#[test]
fn the_private_key_file_is_owner_only() {
    use std::os::unix::fs::PermissionsExt;

    let dir = fresh_dir("key_mode");
    let key_file = dir.join("release.key");
    run(&arguments(&["keygen", "--out", key_file.to_str().unwrap()])).unwrap();
    let mode = fs::metadata(&key_file).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
}

#[test]
fn keygen_refuses_to_overwrite_an_existing_key() {
    let dir = fresh_dir("keygen_twice");
    let key_file = dir.join("release.key");
    let args = arguments(&["keygen", "--out", key_file.to_str().unwrap()]);
    run(&args).unwrap();
    let before = fs::read_to_string(&key_file).unwrap();
    assert!(run(&args).is_err());
    assert_eq!(fs::read_to_string(&key_file).unwrap(), before);
}

#[test]
fn a_signature_from_the_tool_verifies_with_the_launcher_and_the_manifest_parses() {
    let dir = fresh_dir("sign");
    let key_file = dir.join("release.key");
    let public_hex = run(&arguments(&["keygen", "--out", key_file.to_str().unwrap()])).unwrap();
    let manifest_path = dir.join("manifest.json");
    fs::write(&manifest_path, MANIFEST).unwrap();
    run(&arguments(&[
        "sign",
        "--key-file",
        key_file.to_str().unwrap(),
        manifest_path.to_str().unwrap(),
    ]))
    .unwrap();
    let signature = fs::read(dir.join("manifest.json.sig")).unwrap();
    assert_eq!(signature.len(), 64);
    verify_manifest_signature(MANIFEST, &signature, &public_hex).unwrap();
    assert!(verify_manifest_signature(b"tampered", &signature, &public_hex).is_err());
    assert!(parse_manifest(MANIFEST).is_ok());
}

#[test]
fn an_unknown_command_or_missing_flag_is_a_usage_error() {
    assert!(run(&arguments(&["publish"])).is_err());
    assert!(run(&arguments(&["sign", "manifest.json"])).is_err());
    assert!(run(&[]).is_err());
}

#[test]
fn notes_render_the_manifest_changes_as_release_notes() {
    let dir = fresh_dir("notes");
    let manifest = dir.join("manifest.json");
    fs::write(
        &manifest,
        br#"{"channel":"release","commit":"abc","version":"v1.2.0","changes_schema":1,"changes":[
            {"kind":"fix","text":"The lobby no longer drops a guest"},
            {"kind":"feature","text":"Free roam","link":"https://example.invalid/42"},
            {"kind":"perf","text":"Faster warm-up"}],"files":[]}"#,
    )
    .unwrap();
    let notes = run(&arguments(&["notes", manifest.to_str().unwrap()])).unwrap();
    assert_eq!(
        notes,
        "## What's new in v1.2.0\n\n### New\n\n- Free roam ([details](https://example.invalid/42))\n\n### Fixed\n\n- The lobby no longer drops a guest\n\n### Faster\n\n- Faster warm-up"
    );
}

#[test]
fn notes_render_the_manifest_changelog_field() {
    let dir = fresh_dir("notes_changelog");
    let manifest = dir.join("manifest.json");
    fs::write(
        &manifest,
        br###"{"channel":"dev","commit":"abc","version":"u4-dev.1","changelog":"## Highlights\n- Changelog panel\nPlain line","files":[]}"###,
    )
    .unwrap();
    let notes = run(&arguments(&["notes", manifest.to_str().unwrap()])).unwrap();
    assert_eq!(
        notes,
        "## What's new in u4-dev.1\n\n### Highlights\n\n- Changelog panel\nPlain line"
    );
}

#[test]
fn notes_refuse_a_file_that_is_not_a_manifest() {
    let dir = fresh_dir("notes_bad");
    let manifest = dir.join("manifest.json");
    fs::write(&manifest, b"not json").unwrap();
    assert!(run(&arguments(&["notes", manifest.to_str().unwrap()])).is_err());
}

const CHANGES_TOML: &str = "[[change]]\nkind = \"feature\"\ntext = \"Free roam\"\nlink = \"https://example.invalid/42\"\n\n[[change]]\nkind = \"fix\"\ntext = \"The lobby no longer drops a guest\"\n";

#[test]
fn a_generated_manifest_round_trips_through_the_launcher_parser_and_verifies_once_signed() {
    let dir = fresh_dir("manifest");
    let launcher = dir.join("kindred_launcher.exe");
    let hook = dir.join("dishonored_together.dll");
    fs::write(&launcher, b"launcher bytes").unwrap();
    fs::write(&hook, b"hook").unwrap();
    let changes = dir.join("v1.toml");
    fs::write(&changes, CHANGES_TOML).unwrap();
    let out = dir.join("manifest.json");
    let hook_spec = format!("hook:windows:dishonored={}", hook.display());
    let launcher_spec = format!("launcher:windows={}", launcher.display());
    run(&arguments(&[
        "manifest",
        "--out",
        out.to_str().unwrap(),
        "--channel",
        "release",
        "--version",
        "v1.0.0",
        "--commit",
        "abcdef1234",
        "--commit-time",
        "1700000000",
        "--changes",
        changes.to_str().unwrap(),
        "--file",
        &launcher_spec,
        "--file",
        &hook_spec,
    ]))
    .unwrap();
    let bytes = fs::read(&out).unwrap();
    let manifest = parse_manifest(&bytes).unwrap();
    assert_eq!(manifest.channel, "release");
    assert_eq!(manifest.version.as_deref(), Some("v1.0.0"));
    assert_eq!(manifest.commit, "abcdef1234");
    assert_eq!(manifest.commit_time, 1_700_000_000);
    assert_eq!(manifest.changes_schema, 1);
    assert_eq!(manifest.whats_new().len(), 2);
    assert_eq!(manifest.files.len(), 2);
    let hook_file = &manifest.files[1];
    assert_eq!(hook_file.name, "dishonored_together.dll");
    assert_eq!(hook_file.kind, FileKind::Hook);
    assert_eq!(hook_file.game.as_deref(), Some("dishonored"));
    assert_eq!(hook_file.size, 4);
    assert_eq!(hook_file.sha256, encode_hex(&Sha256::digest(b"hook")));
    assert_eq!(manifest.files[0].game, None);

    let key_file = dir.join("release.key");
    let public_hex = run(&arguments(&["keygen", "--out", key_file.to_str().unwrap()])).unwrap();
    run(&arguments(&[
        "sign",
        "--key-file",
        key_file.to_str().unwrap(),
        out.to_str().unwrap(),
    ]))
    .unwrap();
    let signature = fs::read(dir.join("manifest.json.sig")).unwrap();
    verify_manifest_signature(&bytes, &signature, &public_hex).unwrap();
}

#[test]
fn the_manifest_command_refuses_a_bad_file_spec_or_changes_file() {
    let dir = fresh_dir("manifest_bad");
    let out = dir.join("manifest.json");
    let file = dir.join("a.dll");
    fs::write(&file, b"a").unwrap();
    let base = |spec: String, changes: Option<&str>| {
        let mut parts = vec![
            "manifest".to_owned(),
            "--out".to_owned(),
            out.to_str().unwrap().to_owned(),
            "--channel".to_owned(),
            "release".to_owned(),
            "--version".to_owned(),
            "v1".to_owned(),
            "--commit".to_owned(),
            "abc".to_owned(),
            "--commit-time".to_owned(),
            "1".to_owned(),
            "--file".to_owned(),
            spec,
        ];
        if let Some(changes) = changes {
            parts.push("--changes".to_owned());
            parts.push(changes.to_owned());
        }
        parts
    };
    let good = format!("hook:windows={}", file.display());
    assert!(run(&base(good.clone(), None)).is_ok());
    assert!(run(&base(format!("source:windows={}", file.display()), None)).is_err());
    assert!(run(&base("hook:windows".to_owned(), None)).is_err());
    assert!(
        run(&base(
            format!("hook:windows={}", dir.join("missing").display()),
            None
        ))
        .is_err()
    );
    let bad_changes = dir.join("bad.toml");
    fs::write(&bad_changes, "[[change]]\nkind = \"fix\"\ntext = \"  \"\n").unwrap();
    assert!(run(&base(good, Some(bad_changes.to_str().unwrap()))).is_err());
}

#[test]
fn manifest_help_documents_the_changes_file_shape() {
    let help = run(&arguments(&["manifest", "--help"])).unwrap();
    assert!(help.contains("[[change]]"));
    assert!(help.contains("--file <spec>"));
}

#[test]
fn a_launcher_folder_lists_only_launcher_files_under_it() {
    let dir = fresh_dir("manifest_launcher_folder");
    let launcher = dir.join("tool.exe");
    let hook = dir.join("hook.dll");
    fs::write(&launcher, b"launcher bytes").unwrap();
    fs::write(&hook, b"hook").unwrap();
    let out = dir.join("manifest.json");
    let hook_spec = format!("hook:windows:dishonored={}", hook.display());
    let launcher_spec = format!("launcher:windows={}", launcher.display());
    let base = |folder: &str| {
        arguments(&[
            "manifest",
            "--out",
            out.to_str().unwrap(),
            "--channel",
            "dev",
            "--version",
            "u1-dev.80",
            "--commit",
            "abcdef1234",
            "--commit-time",
            "1700000000",
            "--launcher-folder",
            folder,
            "--file",
            &launcher_spec,
            "--file",
            &hook_spec,
        ])
    };
    run(&base("u1-dev.80")).unwrap();
    let manifest = parse_manifest(&fs::read(&out).unwrap()).unwrap();
    assert_eq!(manifest.files[0].name, "u1-dev.80/tool.exe");
    assert_eq!(manifest.files[0].local_name(), "tool.exe");
    assert_eq!(manifest.files[1].name, "hook.dll");
    assert!(run(&base("../up")).is_err());
    assert!(run(&base("a/b")).is_err());
}
