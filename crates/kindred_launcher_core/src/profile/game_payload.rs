use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GamePayload {
    pub file_names: &'static [&'static str],
    pub place: PayloadPlace,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PayloadPlace {
    NextToLauncher,
    InGameFolder(&'static str),
    InWorkDir(&'static str),
}

impl PayloadPlace {
    pub fn resolve(
        self,
        launcher_dir: &Path,
        game_dir: Option<&Path>,
        work_dir: Option<&Path>,
    ) -> Option<PathBuf> {
        match self {
            Self::NextToLauncher => Some(launcher_dir.to_owned()),
            Self::InGameFolder(subdir) => game_dir.map(|dir| join_relative(dir, subdir)),
            Self::InWorkDir(subdir) => work_dir.map(|dir| join_relative(dir, subdir)),
        }
    }

    pub const fn needs_game_folder(self) -> bool {
        matches!(self, Self::InGameFolder(_))
    }
}

fn join_relative(dir: &Path, subdir: &str) -> PathBuf {
    let relative = subdir.trim_matches(['/', '\\']);
    if relative.is_empty() {
        dir.to_owned()
    } else {
        dir.join(relative)
    }
}
