mod game_profile;
mod launch_method;
mod platform_launch;

pub use game_profile::GameProfile;
pub use launch_method::{
    CustomLaunch, GAME_DIR_PLACEHOLDER, HOME_PLACEHOLDER, LaunchMethod, WorkingDir,
    expand_placeholders,
};
pub use platform_launch::{PlatformLaunch, native_exe};
