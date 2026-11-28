use std::path::{Path, PathBuf};

const COMPATIBILITY_TOOLS_FOLDER: &str = "compatibilitytools.d";
const STEAM_COMMON_FOLDER: &str = "steamapps/common";
const OFFICIAL_PROTON_PREFIX: &str = "Proton";
const PROTON_SCRIPT_FILE: &str = "proton";

pub fn find_proton_builds(steam_roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut custom = Vec::new();
    let mut official = Vec::new();
    for root in steam_roots {
        custom.extend(proton_dirs_in(&root.join(COMPATIBILITY_TOOLS_FOLDER), None));
        official.extend(proton_dirs_in(
            &root.join(STEAM_COMMON_FOLDER),
            Some(OFFICIAL_PROTON_PREFIX),
        ));
    }
    sort_newest_first(&mut custom);
    sort_newest_first(&mut official);
    custom.extend(official);
    custom.dedup();
    custom
}

pub fn newest_proton_build(steam_roots: &[PathBuf]) -> Option<PathBuf> {
    find_proton_builds(steam_roots).into_iter().next()
}

fn proton_dirs_in(folder: &Path, name_prefix: Option<&str>) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.join(PROTON_SCRIPT_FILE).is_file())
        .filter(|path| {
            name_prefix.is_none_or(|prefix| {
                path.file_name()
                    .is_some_and(|name| name.to_string_lossy().starts_with(prefix))
            })
        })
        .collect()
}

fn sort_newest_first(builds: &mut [PathBuf]) {
    builds.sort_by_cached_key(|path| std::cmp::Reverse(version_key(path)));
}

fn version_key(path: &Path) -> (Vec<u64>, String) {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let numbers = name
        .split(|c: char| !c.is_ascii_digit())
        .filter_map(|run| run.parse().ok())
        .collect();
    (numbers, name)
}
