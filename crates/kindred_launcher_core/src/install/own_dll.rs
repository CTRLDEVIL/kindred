use std::path::Path;

use kindred_hook::hook_marker::read_hook_marker;

use crate::profile::GameProfile;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DllOrigin {
    Ours { build_commit: String },
    Foreign,
}

impl DllOrigin {
    pub fn describe(&self) -> String {
        match self {
            Self::Ours { build_commit } => format!("ours (build {build_commit})"),
            Self::Foreign => "foreign".to_owned(),
        }
    }

    pub fn is_ours(&self) -> bool {
        matches!(self, Self::Ours { .. })
    }
}

pub fn dll_origin(profile: &dyn GameProfile, dll: &Path) -> DllOrigin {
    let Ok(bytes) = std::fs::read(dll) else {
        return DllOrigin::Foreign;
    };
    match read_hook_marker(&bytes) {
        Some(marker) if marker.game_id == profile.game_id() => DllOrigin::Ours {
            build_commit: marker.build_commit,
        },
        _ => DllOrigin::Foreign,
    }
}

pub fn loader_dll_origin(profile: &dyn GameProfile, game_dir: &Path) -> Option<DllOrigin> {
    let target = game_dir.join(profile.loader_dll_name());
    target.is_file().then(|| dll_origin(profile, &target))
}
