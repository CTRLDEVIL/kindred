use std::path::{Path, PathBuf};

use crate::wine_path::{WINE_C_DRIVE_FOLDER, WINE_C_DRIVE_PREFIX, WINE_ROOT_DRIVE_PREFIX};

pub fn unix_to_wine_path(path: &Path) -> String {
    let text = path.display().to_string();
    if cfg!(windows) || !text.starts_with('/') {
        return text;
    }
    format!("{WINE_ROOT_DRIVE_PREFIX}{}", text.replace('/', "\\"))
}

pub fn wine_to_unix_path(text: &str, prefix: Option<&Path>) -> Option<PathBuf> {
    if cfg!(windows) {
        return Some(PathBuf::from(text));
    }
    if let Some(rest) = strip_drive(text, WINE_ROOT_DRIVE_PREFIX) {
        return Some(PathBuf::from(format!("/{}", rest.replace('\\', "/"))));
    }
    let rest = strip_drive(text, WINE_C_DRIVE_PREFIX)?;
    let drive_c = prefix?.join(WINE_C_DRIVE_FOLDER);
    Some(drive_c.join(rest.replace('\\', "/")))
}

fn strip_drive<'a>(text: &'a str, drive: &str) -> Option<&'a str> {
    let head = text.get(..drive.len())?;
    if !head.eq_ignore_ascii_case(drive) {
        return None;
    }
    Some(text[drive.len()..].trim_start_matches(['\\', '/']))
}
