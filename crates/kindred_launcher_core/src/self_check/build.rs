use crate::app_identity::AppIdentity;
use crate::self_check::CheckSection;
use crate::update::{BuildConfig, Channel, RELEASE_CHANNEL_NAME, build_config};

const DEV_CHANNEL_NAME: &str = "dev";
const UNKNOWN_VERSION_TEXT: &str = "unknown";

pub fn add_build_section(section: &mut CheckSection, app: &AppIdentity) {
    add_build_lines(
        section,
        &build_config(app),
        app.build_commit,
        app.build_commit_time_text,
    );
}

pub fn add_build_lines(
    section: &mut CheckSection,
    config: &BuildConfig,
    commit: &str,
    commit_time_text: &str,
) {
    let channel = match config.channel {
        Channel::Release => RELEASE_CHANNEL_NAME,
        Channel::Dev => DEV_CHANNEL_NAME,
    };
    let version = Some(config.version.as_str())
        .filter(|version| !version.is_empty())
        .unwrap_or(UNKNOWN_VERSION_TEXT);
    section.line("channel", channel, true);
    section.line("version", version, true);
    section.line("commit", commit, true);
    section.line("commit_time", commit_time_text, true);
}
