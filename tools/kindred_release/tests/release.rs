use std::fs;

use kindred_launcher_core::update::{parse_manifest, verify_manifest_signature};
use kindred_release::cli::run;
use kindred_release::key::decode_hex;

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
