use kindred_wire::EnvPrefixes;

use crate::profile::GameProfile;
use crate::update::BuildInputs;

#[derive(Debug, Clone, Copy)]
pub struct AppIdentity {
    pub app_dir_name: &'static str,
    pub old_app_dir_names: &'static [&'static str],
    pub env_prefixes: EnvPrefixes,
    pub log_bundle_title: &'static str,
    pub github_repo: &'static str,
    pub release_update_url: &'static str,
    pub update_public_key_hex: &'static str,
    pub build_inputs: BuildInputs<'static>,
    pub build_commit: &'static str,
    pub build_commit_time_text: &'static str,
    pub user_reg_backup_suffix: &'static str,
    pub games: &'static [&'static dyn GameProfile],
}

impl AppIdentity {
    pub fn default_game(&self) -> &'static dyn GameProfile {
        self.games[0]
    }

    pub fn game_by_id(&self, game_id: &str) -> Option<&'static dyn GameProfile> {
        self.games
            .iter()
            .copied()
            .find(|game| game.game_id() == game_id)
    }
}
