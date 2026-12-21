use std::path::Path;

use serde::{Deserialize, Serialize};

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OsInfo {
    pub summary: String,
    pub family: String,
    pub arch: String,
    pub version: Option<String>,
    pub wine_proton: Option<String>,
}

pub fn detect_os_info() -> OsInfo {
    let family = std::env::consts::OS.to_owned();
    let arch = std::env::consts::ARCH.to_owned();
    let version = detect_os_version();
    let wine_proton = detect_wine_proton();
    let summary = format_os_summary(&family, &arch, version.as_deref(), wine_proton.as_deref());
    OsInfo {
        summary,
        family,
        arch,
        version,
        wine_proton,
    }
}

pub fn parse_os_release_pretty_name(text: &str) -> Option<String> {
    for line in text.lines() {
        let trimmed = line.trim();
        let Some(value) = trimmed.strip_prefix("PRETTY_NAME=") else {
            continue;
        };
        let unquoted = value.trim().trim_matches('"').trim_matches('\'').trim();
        if !unquoted.is_empty() {
            return Some(unquoted.to_owned());
        }
    }
    None
}

pub fn detect_wine_proton_from_env<F>(get_var: F, wineboot_exists: bool) -> Option<String>
where
    F: Fn(&str) -> Option<String>,
{
    let non_empty = |name: &str| get_var(name).map(|v| v.trim().to_owned()).filter(|v| !v.is_empty());
    if let Some(version) = non_empty("PROTON_VERSION") {
        return Some(format!("Proton {version}"));
    }
    if let Some(path) = non_empty("STEAM_COMPAT_PROTON_PATH") {
        let name = Path::new(&path)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or(path);
        return Some(format!("Proton ({name})"));
    }
    if let Some(version) = non_empty("WINE_VERSION") {
        return Some(format!("Wine {version}"));
    }
    if non_empty("STEAM_COMPAT_DATA_PATH").is_some() || non_empty("UMU_ID").is_some() {
        return Some("Proton".to_owned());
    }
    if non_empty("WINEPREFIX").is_some() || wineboot_exists {
        return Some("Wine".to_owned());
    }
    None
}

pub fn format_os_summary(
    family: &str,
    arch: &str,
    version: Option<&str>,
    wine_proton: Option<&str>,
) -> String {
    let mut details = Vec::new();
    if let Some(ver) = version.map(str::trim).filter(|v| !v.is_empty()) {
        details.push(ver.to_owned());
    }
    if let Some(compat) = wine_proton.map(str::trim).filter(|v| !v.is_empty()) {
        details.push(compat.to_owned());
    }
    if details.is_empty() {
        format!("{family} {arch}")
    } else {
        format!("{family} {arch} ({})", details.join(", "))
    }
}

fn detect_os_version() -> Option<String> {
    #[cfg(target_os = "linux")]
    {
        let pretty = std::fs::read_to_string("/etc/os-release")
            .ok()
            .and_then(|text| parse_os_release_pretty_name(&text));
        let kernel = std::fs::read_to_string("/proc/sys/kernel/osrelease")
            .ok()
            .map(|text| text.trim().to_owned())
            .filter(|text| !text.is_empty());
        return match (pretty, kernel) {
            (Some(distro), Some(kernel)) => Some(format!("{distro}, kernel {kernel}")),
            (Some(distro), None) => Some(distro),
            (None, Some(kernel)) => Some(format!("kernel {kernel}")),
            (None, None) => None,
        };
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let output = std::process::Command::new("cmd")
            .args(["/D", "/C", "ver"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .ok()?;
        let line = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        if line.is_empty() {
            return None;
        }
        return Some(line);
    }
    #[cfg(target_os = "macos")]
    {
        let output = std::process::Command::new("sw_vers")
            .arg("-productVersion")
            .output()
            .ok()?;
        let version = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        if version.is_empty() {
            return None;
        }
        return Some(format!("macOS {version}"));
    }
    #[allow(unreachable_code, reason = "fallback for other target platforms")]
    None
}

fn detect_wine_proton() -> Option<String> {
    let wineboot_exists = if cfg!(target_os = "windows") {
        std::env::var_os("SystemRoot").is_some_and(|root| {
            Path::new(&root)
                .join("System32")
                .join("wineboot.exe")
                .is_file()
        })
    } else {
        false
    };
    detect_wine_proton_from_env(|name| std::env::var(name).ok(), wineboot_exists)
}
