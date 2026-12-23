use std::path::Path;
use std::sync::OnceLock;

use kindred_launcher_core::update::{
    AvailableUpdate, BuildConfig, OwnBuild, PayloadTarget, UpdateError, UpdateSource, WhatsNew,
    apply_hook_update_with_payload, apply_update_with_payload, build_config as build_config_of,
    channel_label, check_for_update as check_for_update_of, ensure_game_payload_for_build,
    ensure_missing_hooks_for_build, fetch_release as fetch_release_of, own_build as own_build_of,
    own_build_name as own_build_name_of, payload_running,
};

use crate::saved::data_dir;
use crate::setup::identity;

pub fn build_config() -> &'static BuildConfig {
    static CONFIG: OnceLock<BuildConfig> = OnceLock::new();
    CONFIG.get_or_init(|| build_config_of(identity()))
}

pub fn own_channel_label() -> String {
    channel_label(build_config(), identity().build_commit)
}

pub fn own_build() -> OwnBuild {
    let mut build = own_build_of(identity());
    build.installed_commit = data_dir()
        .and_then(|dir| WhatsNew::load_from(&dir))
        .map(|installed| installed.commit);
    build
}

pub fn own_build_name() -> String {
    own_build_name_of(identity())
}

pub fn check_for_update(
    manifest_url: &str,
    public_key_hex: &str,
    own: &OwnBuild,
    platform: &str,
) -> Result<Option<AvailableUpdate>, UpdateError> {
    check_for_update_of(
        manifest_url,
        public_key_hex,
        own,
        platform,
        identity().default_game().game_id(),
        &identity().user_agent(),
    )
}

pub fn fetch_release(
    manifest_url: &str,
    public_key_hex: &str,
    platform: &str,
) -> Result<AvailableUpdate, UpdateError> {
    fetch_release_of(
        &UpdateSource::parse(manifest_url),
        public_key_hex,
        platform,
        identity().default_game().game_id(),
        &identity().user_agent(),
    )
}

pub fn apply_update(
    update: &AvailableUpdate,
    current_exe: &Path,
    payload: &[PayloadTarget],
) -> Result<Vec<String>, UpdateError> {
    apply_update_with_payload(
        update,
        current_exe,
        identity().games,
        payload,
        &payload_running,
    )
}

pub fn apply_hook_update(
    update: &AvailableUpdate,
    current_exe: &Path,
    payload: &[PayloadTarget],
) -> Result<Vec<String>, UpdateError> {
    apply_hook_update_with_payload(
        update,
        current_exe,
        identity().games,
        payload,
        &payload_running,
    )
}

pub fn ensure_game_payload(
    update: &AvailableUpdate,
    own: &OwnBuild,
    payload: &[PayloadTarget],
) -> Result<Vec<String>, UpdateError> {
    ensure_game_payload_for_build(update, own, payload, &payload_running)
}

pub fn ensure_missing_hooks(
    update: &AvailableUpdate,
    own: &OwnBuild,
    launcher_dir: &Path,
    payload: &[PayloadTarget],
) -> Result<Vec<String>, UpdateError> {
    ensure_missing_hooks_for_build(update, own, launcher_dir, payload)
}
