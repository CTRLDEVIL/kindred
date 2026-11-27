use std::path::{Path, PathBuf};
use std::process::Command;

pub fn enter_workspace_root() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(Path::to_path_buf);
    if let Some(root) = root {
        let _ = std::env::set_current_dir(root);
    }
}

pub fn rust_files(paths: &[String]) -> Result<Vec<String>, String> {
    let candidates = if paths.is_empty() {
        tracked_rust_files()?
    } else {
        paths.to_vec()
    };
    Ok(candidates
        .into_iter()
        .filter(|path| path.ends_with(".rs") && Path::new(path).is_file() && !is_vendored(path))
        .collect())
}

pub fn read_lines(path: &str) -> Result<Vec<String>, String> {
    let text = read_text(path)?;
    Ok(text.lines().map(str::to_owned).collect())
}

pub fn read_text(path: &str) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))
}

pub fn normalized(path: &str) -> String {
    let mut path_buf = PathBuf::from(path);
    if path_buf.is_absolute()
        && let Ok(current) = std::env::current_dir()
        && let Ok(relative) = path_buf.strip_prefix(&current)
    {
        path_buf = relative.to_path_buf();
    }
    let text = path_buf.to_string_lossy().replace('\\', "/");
    let mut trimmed = text.as_str();
    while let Some(rest) = trimmed.strip_prefix("./") {
        trimmed = rest;
    }
    trimmed.to_owned()
}

pub fn src_parts(path: &str) -> Option<Vec<String>> {
    let normal = normalized(path);
    let parts: Vec<String> = normal.split('/').map(str::to_owned).collect();
    if parts[0] == "src" {
        return Some(parts);
    }
    if parts.len() > 3 && parts[0] == "crates" && parts[2] == "src" {
        return Some(parts[2..].to_vec());
    }
    None
}

pub fn in_src(path: &str) -> bool {
    src_parts(path).is_some()
}

pub fn brace_delta(line: &str) -> i32 {
    line.matches('{').count() as i32 - line.matches('}').count() as i32
}

fn tracked_rust_files() -> Result<Vec<String>, String> {
    let output = Command::new("git")
        .args(["ls-files", "*.rs"])
        .output()
        .map_err(|error| format!("git ls-files: {error}"))?;
    if !output.status.success() {
        return Err("git ls-files failed".to_owned());
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|file| !file.is_empty() && !is_vendored(file))
        .map(str::to_owned)
        .collect())
}

fn is_vendored(path: &str) -> bool {
    normalized(path).starts_with("vendor/")
}
