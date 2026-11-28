mod game_profile;
mod launch_method;

pub use game_profile::GameProfile;
pub use launch_method::{CustomLaunch, LaunchMethod, WorkingDir, expand_placeholders};
