use std::process::Command;

use crate::identity::resolve_build_identity;
use crate::{
    CHANNEL_ENV, COMMIT_ENV, COMMIT_TIME_ENV, DEV_LOG_TOKEN_ENV, DEV_UPDATE_URL_ENV,
    RELEASE_PUBLIC_KEY_HEX_ENV, VERSION_ENV,
};

const INPUT_SUFFIXES: [&str; 7] = [
    "CHANNEL",
    "VERSION",
    "COMMIT",
    "COMMIT_TIME",
    "UPDATE_PUBLIC_KEY_HEX",
    "UPDATE_URL",
    "LOG_TOKEN",
];
const CI_INPUTS: [&str; 3] = ["GITHUB_REF_TYPE", "GITHUB_REF_NAME", "GITHUB_SHA"];

pub fn emit_build_identity(app_env_prefix: &str) {
    for prefix in [app_env_prefix, "KINDRED_"] {
        if prefix.is_empty() {
            continue;
        }
        for suffix in INPUT_SUFFIXES {
            println!("cargo:rerun-if-env-changed={prefix}{suffix}");
        }
    }
    for name in CI_INPUTS {
        println!("cargo:rerun-if-env-changed={name}");
    }
    watch_git_head();
    let identity = resolve_build_identity(
        app_env_prefix,
        &|name| std::env::var(name).ok(),
        &git_output,
    );
    let pairs = [
        (CHANNEL_ENV, identity.channel),
        (VERSION_ENV, identity.version),
        (COMMIT_ENV, Some(identity.commit)),
        (COMMIT_TIME_ENV, Some(identity.commit_time)),
        (RELEASE_PUBLIC_KEY_HEX_ENV, identity.release_public_key_hex),
        (DEV_UPDATE_URL_ENV, identity.dev_update_url),
        (DEV_LOG_TOKEN_ENV, identity.dev_log_token),
    ];
    for (name, value) in pairs {
        if let Some(value) = value {
            println!("cargo:rustc-env={name}={value}");
        }
    }
}

fn git_output(args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8(output.stdout).ok()?.trim().to_owned();
    (!text.is_empty()).then_some(text)
}

fn watch_git_head() {
    for path in ["logs/HEAD", "packed-refs", "HEAD"] {
        if let Some(found) = git_output(&["rev-parse", "--git-path", path]) {
            println!("cargo:rerun-if-changed={found}");
        }
    }
    if let Some(branch) = git_output(&["symbolic-ref", "-q", "HEAD"])
        && let Some(reference) = git_output(&["rev-parse", "--git-path", &branch])
    {
        println!("cargo:rerun-if-changed={reference}");
    }
}
