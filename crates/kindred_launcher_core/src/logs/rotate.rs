use std::io;
use std::path::{Path, PathBuf};

use crate::logs::LOG_FILES_KEPT;

pub fn rotate_log(path: &Path) -> io::Result<()> {
    let numbered = |number: usize| {
        let mut name = path.as_os_str().to_owned();
        name.push(format!(".{number}"));
        PathBuf::from(name)
    };
    let oldest = LOG_FILES_KEPT - 1;
    let _ = std::fs::remove_file(numbered(oldest));
    let mut first_error = None;
    let mut step = |from: PathBuf, to: PathBuf| {
        if from.exists()
            && let Err(error) = std::fs::rename(from, to)
        {
            first_error.get_or_insert(error);
        }
    };
    for number in (1..oldest).rev() {
        step(numbered(number), numbered(number + 1));
    }
    step(path.to_path_buf(), numbered(1));
    first_error.map_or(Ok(()), Err)
}
