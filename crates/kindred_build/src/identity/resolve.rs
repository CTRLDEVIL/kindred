use crate::{RELEASE_CHANNEL_NAME, UNKNOWN_COMMIT, UNKNOWN_COMMIT_TIME};

const KINDRED_INPUT_PREFIX: &str = "KINDRED_";
const GITHUB_TAG_REF_TYPE: &str = "tag";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildIdentity {
    pub channel: Option<String>,
    pub version: Option<String>,
    pub commit: String,
    pub commit_time: String,
    pub release_public_key_hex: Option<String>,
    pub dev_update_url: Option<String>,
    pub dev_log_token: Option<String>,
}

pub fn resolve_build_identity(
    app_env_prefix: &str,
    env: &dyn Fn(&str) -> Option<String>,
    git: &dyn Fn(&[&str]) -> Option<String>,
) -> BuildIdentity {
    let read = |suffix: &str| {
        [app_env_prefix, KINDRED_INPUT_PREFIX]
            .iter()
            .filter(|prefix| !prefix.is_empty())
            .find_map(|prefix| non_empty(env(&format!("{prefix}{suffix}"))))
    };
    let built_from_tag = non_empty(env("GITHUB_REF_TYPE")).as_deref() == Some(GITHUB_TAG_REF_TYPE);
    let tag = built_from_tag
        .then(|| non_empty(env("GITHUB_REF_NAME")))
        .flatten();
    let channel = read("CHANNEL").or_else(|| tag.as_ref().map(|_| RELEASE_CHANNEL_NAME.to_owned()));
    let version = read("VERSION")
        .or(tag)
        .or_else(|| non_empty(env("CARGO_PKG_VERSION")));
    let commit = read("COMMIT")
        .or_else(|| non_empty(env("GITHUB_SHA")))
        .or_else(|| non_empty(git(&["rev-parse", "HEAD"])))
        .unwrap_or_else(|| UNKNOWN_COMMIT.to_owned());
    let commit_time = read("COMMIT_TIME")
        .filter(|text| text.parse::<u64>().is_ok())
        .or_else(|| {
            (commit != UNKNOWN_COMMIT)
                .then(|| non_empty(git(&["show", "-s", "--format=%ct", &commit])))
                .flatten()
        })
        .unwrap_or_else(|| UNKNOWN_COMMIT_TIME.to_owned());
    BuildIdentity {
        channel,
        version,
        commit,
        commit_time,
        release_public_key_hex: read("UPDATE_PUBLIC_KEY_HEX"),
        dev_update_url: read("UPDATE_URL"),
        dev_log_token: read("LOG_TOKEN"),
    }
}

fn non_empty(value: Option<String>) -> Option<String> {
    value
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
}
