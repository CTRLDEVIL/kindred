use std::path::Path;
use std::sync::OnceLock;

use kindred_launcher_core::update::{
    AvailableUpdate, BuildConfig, OwnBuild, UpdateError, apply_hook_update as apply_hook_update_to,
    apply_update as apply_update_to, build_config as build_config_of, channel_label,
    check_for_update as check_for_update_of, own_build as own_build_of,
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

pub fn apply_update(update: &AvailableUpdate, current_exe: &Path) -> Result<(), UpdateError> {
    apply_update_to(update, current_exe, identity().games)
}

pub fn apply_hook_update(update: &AvailableUpdate, current_exe: &Path) -> Result<(), UpdateError> {
    apply_hook_update_to(update, current_exe, identity().games)
}
