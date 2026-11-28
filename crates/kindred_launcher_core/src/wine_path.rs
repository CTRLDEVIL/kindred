mod convert;
mod home;

pub use convert::{unix_to_wine_path, wine_to_unix_path};
pub use home::{expand_tilde, home_text};

pub const WINE_ROOT_DRIVE_PREFIX: &str = "Z:";
pub const WINE_C_DRIVE_PREFIX: &str = "C:";
pub const WINE_C_DRIVE_FOLDER: &str = "drive_c";
