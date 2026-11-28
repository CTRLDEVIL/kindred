use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use crate::install::cmdline_runs_exe;
use crate::proton::{PROTON_PATH_ENV, find_proton_files_dir};

const COMPAT_DATA_ENV: &str = "STEAM_COMPAT_DATA_PATH";
const WINEPREFIX_ENV: &str = "WINEPREFIX";
const PREFIX_FOLDER_NAME: &str = "pfx";
const CONFIG_INFO_NAME: &str = "config_info";
const WINESERVER_RELATIVE_PATH: &str = "bin/wineserver";
const PROTON_FILES_FOLDER_NAME: &str = "files";
const SECONDS_BEFORE_KILL: u64 = 5;
const POLL_MILLIS: u64 = 100;

pub fn environ_uses_compat_dir(environ: &[u8], compat_dir: &Path) -> bool {
    let compat = compat_dir.to_string_lossy();
    let compat = compat.trim_end_matches('/');
    let prefix = format!("{compat}/{PREFIX_FOLDER_NAME}");
    environ
        .split(|byte| *byte == 0)
        .filter_map(|entry| std::str::from_utf8(entry).ok())
        .filter_map(|entry| entry.split_once('='))
        .any(|(name, value)| {
            let value = value.trim_end_matches('/');
            (name == COMPAT_DATA_ENV && value == compat)
                || (name == WINEPREFIX_ENV && (value == prefix || value == compat))
        })
}

pub fn pids_to_stop(
    proc_root: &Path,
    compat_dir: &Path,
    exe_names: &[&str],
    own_pid: u32,
) -> Vec<u32> {
    let Ok(entries) = std::fs::read_dir(proc_root) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let pid = entry.file_name().to_str()?.parse::<u32>().ok()?;
            if pid == own_pid {
                return None;
            }
            let in_prefix = std::fs::read(entry.path().join("environ"))
                .is_ok_and(|environ| environ_uses_compat_dir(&environ, compat_dir));
            let is_game_exe = || {
                std::fs::read(entry.path().join("cmdline"))
                    .is_ok_and(|cmdline| cmdline_runs_exe(&cmdline, exe_names))
            };
            (in_prefix || is_game_exe()).then_some(pid)
        })
        .collect()
}

pub fn proton_dir_from_environ(environ: &[u8]) -> Option<PathBuf> {
    let prefix = format!("{PROTON_PATH_ENV}=");
    environ
        .split(|byte| *byte == 0)
        .filter_map(|entry| std::str::from_utf8(entry).ok())
        .find_map(|entry| entry.strip_prefix(prefix.as_str()))
        .filter(|value| value.starts_with('/'))
        .map(PathBuf::from)
}

pub fn wineserver_in_proton_dir(proton_dir: &Path) -> Option<PathBuf> {
    [
        proton_dir
            .join(PROTON_FILES_FOLDER_NAME)
            .join(WINESERVER_RELATIVE_PATH),
        proton_dir.join(WINESERVER_RELATIVE_PATH),
    ]
    .into_iter()
    .find(|wineserver| wineserver.is_file())
}

pub fn wineserver_of_processes(proc_root: &Path, pids: &[u32]) -> Option<PathBuf> {
    pids.iter().find_map(|pid| {
        let environ = std::fs::read(proc_root.join(pid.to_string()).join("environ")).ok()?;
        wineserver_in_proton_dir(&proton_dir_from_environ(&environ)?)
    })
}

pub fn stop_prefix_processes(compat_dir: &Path, exe_names: &[&str]) {
    if cfg!(windows) {
        return;
    }
    let proc_root = Path::new("/proc");
    let own_pid = std::process::id();
    let first_pids = pids_to_stop(proc_root, compat_dir, exe_names, own_pid);
    let umu_wineserver = wineserver_of_processes(proc_root, &first_pids);
    signal_processes("-TERM", &first_pids);
    let deadline = Instant::now() + Duration::from_secs(SECONDS_BEFORE_KILL);
    while Instant::now() < deadline
        && !pids_to_stop(proc_root, compat_dir, exe_names, own_pid).is_empty()
    {
        std::thread::sleep(Duration::from_millis(POLL_MILLIS));
    }
    signal_processes(
        "-KILL",
        &pids_to_stop(proc_root, compat_dir, exe_names, own_pid),
    );
    kill_wineserver(compat_dir, umu_wineserver);
}

fn signal_processes(signal: &str, pids: &[u32]) {
    if pids.is_empty() {
        return;
    }
    let _ = Command::new("kill")
        .arg(signal)
        .arg("--")
        .args(pids.iter().map(u32::to_string))
        .status();
}

fn wineserver_for(compat_dir: &Path) -> Option<PathBuf> {
    let config_info = std::fs::read_to_string(compat_dir.join(CONFIG_INFO_NAME)).ok()?;
    let wineserver = find_proton_files_dir(&config_info)?.join(WINESERVER_RELATIVE_PATH);
    wineserver.is_file().then_some(wineserver)
}

fn wine_prefix_in(compat_dir: &Path) -> Option<PathBuf> {
    let steam_prefix = compat_dir.join(PREFIX_FOLDER_NAME);
    if steam_prefix.is_dir() {
        return Some(steam_prefix);
    }
    compat_dir.is_dir().then(|| compat_dir.to_path_buf())
}

fn kill_wineserver(compat_dir: &Path, umu_wineserver: Option<PathBuf>) {
    let Some(wineserver) = wineserver_for(compat_dir).or(umu_wineserver) else {
        return;
    };
    let Some(prefix) = wine_prefix_in(compat_dir) else {
        return;
    };
    let _ = Command::new(wineserver)
        .arg("-k")
        .env(WINEPREFIX_ENV, prefix)
        .status();
}
