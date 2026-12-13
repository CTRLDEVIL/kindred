use kindred_launcher_core::download::parse_manifest;

const MANIFEST_URL: &str = "https://example.test/game/files.json?token=1";
const SHA: &str = "0000000000000000000000000000000000000000000000000000000000000000";

fn manifest_with(files: &str) -> String {
    format!(r#"{{ "version": 1, "files": [ {files} ] }}"#)
}

#[test]
fn a_valid_manifest_resolves_urls_against_its_own_address() {
    let text = manifest_with(&format!(
        r#"{{ "path": "data/core.pak", "url": "core.pak", "size": 5, "sha256": "{SHA}" }},
           {{ "path": "a.bin" }},
           {{ "path": "b.bin", "url": "/cdn/b.bin" }},
           {{ "path": "c.bin", "url": "https://other.test/c.bin" }}"#
    ));
    let manifest = parse_manifest(&text, MANIFEST_URL).expect("manifest parses");
    let urls: Vec<&str> = manifest
        .files
        .iter()
        .map(|file| file.url.as_str())
        .collect();
    assert_eq!(
        urls,
        [
            "https://example.test/game/core.pak",
            "https://example.test/game/a.bin",
            "https://example.test/cdn/b.bin",
            "https://other.test/c.bin"
        ]
    );
    assert_eq!(manifest.files[0].size, Some(5));
    assert_eq!(manifest.files[1].sha256, None);
}

#[test]
fn paths_that_escape_or_repeat_are_refused() {
    for path in [
        "../x",
        "/x",
        "C:\\x",
        "a/../../x",
        "a\\b",
        "a//b",
        "a/./b",
        "a/b/",
        "x.part",
        "X.PART.JSON",
    ] {
        let text = manifest_with(&format!(r#"{{ "path": {path:?} }}"#));
        assert!(
            parse_manifest(&text, MANIFEST_URL).is_err(),
            "{path} must be refused"
        );
    }
    let twice = manifest_with(r#"{ "path": "x" }, { "path": "x" }"#);
    let error = parse_manifest(&twice, MANIFEST_URL).expect_err("duplicate is refused");
    assert!(error.player.contains("listed twice"));
    let cased = manifest_with(r#"{ "path": "A.bin" }, { "path": "a.bin" }"#);
    assert!(parse_manifest(&cased, MANIFEST_URL).is_err());
}

#[test]
fn a_plain_http_address_is_refused() {
    let text = manifest_with(r#"{ "path": "a.bin", "url": "http://example.test/a.bin" }"#);
    assert!(parse_manifest(&text, MANIFEST_URL).is_err());
    let query = manifest_with(r#"{ "path": "a.bin", "url": "a.bin?next=http://x" }"#);
    assert!(parse_manifest(&query, MANIFEST_URL).is_ok());
}

#[test]
fn an_unknown_version_is_refused_in_plain_words() {
    let error = parse_manifest(r#"{ "version": 2, "files": 7 }"#, MANIFEST_URL)
        .expect_err("version 2 is refused");
    assert!(error.player.contains("version 2"));
}

#[test]
fn a_malformed_sha_is_refused() {
    let text = manifest_with(r#"{ "path": "x", "sha256": "abc" }"#);
    assert!(parse_manifest(&text, MANIFEST_URL).is_err());
}
