use std::path::Path;
use std::sync::OnceLock;

use kindred_launcher_core::update::{
    AvailableUpdate, BuildConfig, OwnBuild, PayloadTarget, UpdateError, UpdateSource,
    apply_hook_update_with_payload, apply_update_with_payload, build_config as build_config_of,
    channel_label, check_for_update as check_for_update_of, fetch_release as fetch_release_of,
    install_game_payload as install_game_payload_of, own_build as own_build_of, payload_running,
};

use crate::setup::identity;

pub fn build_config() -> &'static BuildConfig {
    static CONFIG: OnceLock<BuildConfig> = OnceLock::new();
    CONFIG.get_or_init(|| build_config_of(identity()))
}

pub fn own_channel_label() -> String {
    channel_label(build_config(), identity().build_commit)
}

pub fn own_build() -> OwnBuild {
    own_build_of(identity())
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

pub fn install_game_payload(
    update: &AvailableUpdate,
    payload: &[PayloadTarget],
) -> Result<Vec<String>, UpdateError> {
    install_game_payload_of(update, payload, &payload_running)
}
