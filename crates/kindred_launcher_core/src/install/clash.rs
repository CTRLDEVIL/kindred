use std::path::Path;

use crate::install::ModStatus;

const PROXY_DLL_STEMS: [&str; 11] = [
    "winmm",
    "winhttp",
    "version",
    "dxgi",
    "d3d11",
    "d3d9",
    "dinput8",
    "xinput1_3",
    "xinput1_4",
    "xinput9_1_0",
    "dsound",
];

/// The files in a game folder named like a system dll a mod loader stands in for, which another mod may have
/// put there. Our own loader is left out while it is installed.
pub fn proxy_dlls_in_the_way<S: AsRef<str>>(
    file_names: &[S],
    loader_dll_name: &str,
    status: ModStatus,
) -> Vec<String> {
    let ours_is_installed = matches!(status, ModStatus::Current | ModStatus::Outdated);
    let mut found: Vec<String> = file_names
        .iter()
        .map(AsRef::as_ref)
        .filter(|name| is_proxy_dll_name(name))
        .filter(|name| !(ours_is_installed && name.eq_ignore_ascii_case(loader_dll_name)))
        .map(str::to_owned)
        .collect();
    found.sort_by_key(|name| name.to_ascii_lowercase());
    found
}

pub fn file_names_in(dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| entry.path().is_file())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect()
}

fn is_proxy_dll_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower
        .strip_suffix(".dll")
        .is_some_and(|stem| PROXY_DLL_STEMS.contains(&stem))
}
