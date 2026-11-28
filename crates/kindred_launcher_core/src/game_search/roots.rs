use std::path::{Path, PathBuf};

use crate::steam::library_paths;

const LIBRARY_FOLDERS_FILE: &str = "libraryfolders.vdf";
const WINDOWS_DRIVE_LETTERS: &str = "CDEFGHIJKLMNOPQRSTUVWXYZ";
const WINDOWS_LIKELY_FOLDERS: [&str; 7] = [
    "XboxGames",
    "SteamLibrary",
    "Games",
    "Program Files\\Steam\\steamapps\\common",
    "Program Files (x86)\\Steam\\steamapps\\common",
    "Program Files",
    "Program Files (x86)",
];
const LINUX_MOUNT_ROOTS: [&str; 3] = ["/mnt", "/media", "/run/media"];

pub fn likely_search_roots(home: Option<&Path>, steam_roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut roots = Vec::new();
    for library in steam_libraries(steam_roots) {
        push_existing(&mut roots, library.join("steamapps").join("common"));
    }
    if cfg!(windows) {
        let drives: Vec<PathBuf> = WINDOWS_DRIVE_LETTERS
            .chars()
            .map(|letter| PathBuf::from(format!("{letter}:\\")))
            .filter(|drive| drive.is_dir())
            .collect();
        for drive in &drives {
            for folder in WINDOWS_LIKELY_FOLDERS {
                push_existing(&mut roots, drive.join(folder));
            }
        }
        for drive in drives {
            push_existing(&mut roots, drive);
        }
    } else {
        if let Some(home) = home {
            push_existing(&mut roots, home.join("Games"));
        }
        for mount in LINUX_MOUNT_ROOTS {
            push_existing(&mut roots, PathBuf::from(mount));
        }
        if let Some(home) = home {
            push_existing(&mut roots, home.to_owned());
        }
    }
    roots
}

fn steam_libraries(steam_roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut libraries = Vec::new();
    for root in steam_roots {
        push_existing(&mut libraries, root.clone());
        let listing = [
            root.join("steamapps").join(LIBRARY_FOLDERS_FILE),
            root.join("config").join(LIBRARY_FOLDERS_FILE),
        ]
        .iter()
        .find_map(|path| std::fs::read_to_string(path).ok());
        for library in listing.iter().flat_map(|text| library_paths(text)) {
            push_existing(&mut libraries, library);
        }
    }
    libraries
}

fn push_existing(list: &mut Vec<PathBuf>, path: PathBuf) {
    if path.is_dir() && !list.contains(&path) {
        list.push(path);
    }
}
