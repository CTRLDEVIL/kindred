use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

use kindred_hook::log_stamp::{header_line, role_of_log_name, stamped_line, unix_millis_now};

use crate::logs::{ROTATION_LOCK_SUFFIX, rotate_log};

pub struct LogWriter {
    file: File,
}

impl LogWriter {
    pub fn start(dir: &Path, name: &str, build_commit: &str) -> io::Result<Self> {
        std::fs::create_dir_all(dir)?;
        let path = dir.join(name);
        let _rotation_lock = take_rotation_lock(dir, name);
        let _ = rotate_log(&path);
        let file = OpenOptions::new().create(true).append(true).open(path)?;
        let mut writer = Self { file };
        writeln!(
            writer.file,
            "{}",
            header_line(unix_millis_now(), build_commit, role_of_log_name(name))
        )?;
        Ok(writer)
    }

    pub fn write_line(&mut self, line: &str) -> io::Result<()> {
        writeln!(self.file, "{}", stamped_line(unix_millis_now(), line))?;
        self.file.flush()
    }
}

fn take_rotation_lock(dir: &Path, name: &str) -> Option<File> {
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(dir.join(format!("{name}{ROTATION_LOCK_SUFFIX}")))
        .ok()?;
    file.lock().ok()?;
    Some(file)
}
