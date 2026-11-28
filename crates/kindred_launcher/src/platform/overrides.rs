use kindred_launcher_core::GameProfile;
use kindred_launcher_core::proton::{self, OverrideError};
use kindred_launcher_core::settings::Settings;
use kindred_launcher_core::steam::GameInstall;

use crate::setup::identity;

pub fn add_override<P: GameProfile + 'static>(
    game: &GameInstall<P>,
    settings: &Settings,
) -> Result<bool, OverrideError> {
    proton::add_override(game, settings, identity().user_reg_backup_suffix)
}

pub fn remove_override<P: GameProfile + 'static>(
    game: &GameInstall<P>,
    settings: &Settings,
) -> Result<bool, OverrideError> {
    proton::remove_override(game, settings, identity().user_reg_backup_suffix)
}
