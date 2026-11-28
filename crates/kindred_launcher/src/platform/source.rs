use std::path::{Path, PathBuf};

use kindred_launcher_core::GameProfile;
use kindred_launcher_core::install::fetch_dll_from_ci as fetch_dll_from_repo;

use crate::setup::identity;

pub fn fetch_dll_from_ci(profile: &dyn GameProfile, cache_dir: &Path) -> Result<PathBuf, String> {
    fetch_dll_from_repo(profile, cache_dir, identity().github_repo)
}
