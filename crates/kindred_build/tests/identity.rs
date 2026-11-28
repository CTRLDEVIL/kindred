use std::collections::HashMap;

use kindred_build::{BuildIdentity, resolve_build_identity};

const APP_PREFIX: &str = "SOLOTOGETHER_";
const GIT_COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

fn resolve(pairs: &[(&str, &str)], git_works: bool) -> BuildIdentity {
    let env: HashMap<String, String> = pairs
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect();
    resolve_build_identity(APP_PREFIX, &|name| env.get(name).cloned(), &|args| {
        if !git_works {
            return None;
        }
        match args.first().copied() {
            Some("rev-parse") => Some(GIT_COMMIT.to_owned()),
            Some("show") => Some("1700000000".to_owned()),
            _ => None,
        }
    })
}

#[test]
fn a_local_build_is_a_dev_build_named_after_its_git_commit() {
    let identity = resolve(&[("CARGO_PKG_VERSION", "0.4.0")], true);
    assert_eq!(identity.channel, None);
    assert_eq!(identity.version.as_deref(), Some("0.4.0"));
    assert_eq!(identity.commit, GIT_COMMIT);
    assert_eq!(identity.commit_time, "1700000000");
}

#[test]
fn a_build_without_git_or_inputs_says_unknown_instead_of_failing() {
    let identity = resolve(&[], false);
    assert_eq!(identity.commit, "unknown");
    assert_eq!(identity.commit_time, "0");
    assert_eq!(identity.version, None);
}

#[test]
fn a_tag_build_on_github_is_a_release_named_after_its_tag() {
    let identity = resolve(
        &[
            ("GITHUB_REF_TYPE", "tag"),
            ("GITHUB_REF_NAME", "v0.5.0"),
            ("GITHUB_SHA", "feedface"),
            ("KINDRED_UPDATE_PUBLIC_KEY_HEX", "abcd"),
        ],
        false,
    );
    assert_eq!(identity.channel.as_deref(), Some("release"));
    assert_eq!(identity.version.as_deref(), Some("v0.5.0"));
    assert_eq!(identity.commit, "feedface");
    assert_eq!(identity.release_public_key_hex.as_deref(), Some("abcd"));
}

#[test]
fn the_app_prefix_wins_over_the_kindred_names_and_ci() {
    let identity = resolve(
        &[
            ("SOLOTOGETHER_CHANNEL", "release"),
            ("KINDRED_CHANNEL", "dev"),
            ("SOLOTOGETHER_VERSION", "v1.0.0"),
            ("GITHUB_REF_TYPE", "tag"),
            ("GITHUB_REF_NAME", "v0.9.0"),
            ("SOLOTOGETHER_COMMIT", "aaaa"),
            ("SOLOTOGETHER_COMMIT_TIME", "42"),
            (
                "SOLOTOGETHER_UPDATE_URL",
                "https://dev.invalid/manifest.json",
            ),
            ("SOLOTOGETHER_LOG_TOKEN", " token "),
        ],
        true,
    );
    assert_eq!(identity.channel.as_deref(), Some("release"));
    assert_eq!(identity.version.as_deref(), Some("v1.0.0"));
    assert_eq!(identity.commit, "aaaa");
    assert_eq!(identity.commit_time, "42");
    assert_eq!(
        identity.dev_update_url.as_deref(),
        Some("https://dev.invalid/manifest.json")
    );
    assert_eq!(identity.dev_log_token.as_deref(), Some("token"));
}

#[test]
fn a_commit_time_that_is_not_a_number_falls_back_to_git() {
    let identity = resolve(&[("KINDRED_COMMIT_TIME", "yesterday")], true);
    assert_eq!(identity.commit_time, "1700000000");
}

#[test]
fn blank_inputs_count_as_unset() {
    let identity = resolve(
        &[("SOLOTOGETHER_CHANNEL", "  "), ("KINDRED_COMMIT", "")],
        true,
    );
    assert_eq!(identity.channel, None);
    assert_eq!(identity.commit, GIT_COMMIT);
}
