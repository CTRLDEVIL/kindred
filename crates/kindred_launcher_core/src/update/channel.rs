use crate::app_identity::AppIdentity;
use crate::update::{RELEASE_CHANNEL_NAME, short_commit};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    Dev,
    Release,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct BuildInputs<'a> {
    pub channel: Option<&'a str>,
    pub version: Option<&'a str>,
    pub dev_update_url: Option<&'a str>,
    pub dev_log_token: Option<&'a str>,
    pub release_public_key_hex: Option<&'a str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildConfig {
    pub channel: Channel,
    pub version: String,
    pub update_url: Option<String>,
    pub log_token: Option<String>,
    pub public_key_hex: String,
}

pub fn resolve_build_config(
    inputs: BuildInputs,
    release_update_url: &str,
    dev_public_key_hex: &str,
) -> BuildConfig {
    let version = inputs.version.map(str::trim).unwrap_or_default().to_owned();
    let asks_for_release = inputs.channel.map(str::trim) == Some(RELEASE_CHANNEL_NAME);
    if asks_for_release || !cfg!(feature = "dev-channel") {
        return BuildConfig {
            channel: Channel::Release,
            version,
            update_url: Some(release_update_url.trim())
                .filter(|url| !url.is_empty())
                .map(str::to_owned),
            log_token: None,
            public_key_hex: inputs
                .release_public_key_hex
                .map(str::trim)
                .unwrap_or_default()
                .to_owned(),
        };
    }
    BuildConfig {
        channel: Channel::Dev,
        version,
        update_url: inputs.dev_update_url.map(str::to_owned),
        log_token: inputs.dev_log_token.map(str::to_owned),
        public_key_hex: dev_public_key_hex.to_owned(),
    }
}

pub const fn has_dev_channel() -> bool {
    cfg!(feature = "dev-channel")
}

pub fn build_config(app: &AppIdentity) -> BuildConfig {
    resolve_build_config(
        app.build_inputs,
        app.release_update_url,
        app.update_public_key_hex,
    )
}

pub fn channel_label(config: &BuildConfig, commit: &str) -> String {
    match config.channel {
        Channel::Release if config.version.is_empty() => RELEASE_CHANNEL_NAME.to_owned(),
        Channel::Release => format!("{RELEASE_CHANNEL_NAME} {}", config.version),
        Channel::Dev if config.version.is_empty() => format!("dev {}", short_commit(commit)),
        Channel::Dev => format!("dev {}", config.version),
    }
}

pub fn own_channel_label(app: &AppIdentity) -> String {
    channel_label(&build_config(app), app.build_commit)
}
