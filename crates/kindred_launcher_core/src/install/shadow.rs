use std::ffi::{OsStr, OsString};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::install::sha256_file;
use crate::profile::ShadowSpec;

/// Builds or refreshes a folder that looks like the game install but is ours to write in: every
/// top-level entry is a symlink except the replaced files (copies from `replacement_dir`) and the
/// writable dirs (seeded once). The caller guarantees `shadow_dir` is not inside the install.
pub fn refresh_shadow_folder(
    install_dir: &Path,
    shadow_dir: &Path,
    spec: &ShadowSpec,
    replacement_dir: &Path,
) -> io::Result<()> {
    fs::create_dir_all(shadow_dir)?;
    let mut installed_names = Vec::new();
    for entry in fs::read_dir(install_dir)? {
        let name = entry?.file_name();
        if !is_listed(spec.replaced_files, &name) && !is_listed(spec.writable_dirs, &name) {
            link_to_install(&install_dir.join(&name), &shadow_dir.join(&name))?;
        }
        installed_names.push(name);
    }
    remove_links_to_removed_entries(shadow_dir, &installed_names)?;
    for name in spec.writable_dirs {
        seed_writable_dir(&install_dir.join(name), &shadow_dir.join(name))?;
    }
    for name in spec.replaced_files {
        copy_replacement(&replacement_dir.join(name), &shadow_dir.join(name))?;
    }
    Ok(())
}

fn is_listed(names: &[&str], name: &OsStr) -> bool {
    names
        .iter()
        .any(|listed| listed.eq_ignore_ascii_case(&name.to_string_lossy()))
}

fn link_to_install(target: &Path, link: &Path) -> io::Result<()> {
    match fs::symlink_metadata(link) {
        Ok(existing) if existing.is_symlink() => {
            if fs::read_link(link)? == target {
                return Ok(());
            }
            remove_link(link)?;
        }
        Ok(_) => {
            return Err(io::Error::other(format!(
                "{} is a real file or folder in the shadow folder where a link to the install belongs",
                link.display()
            )));
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    make_link(target, link)
}

#[cfg(unix)]
fn make_link(target: &Path, link: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(target, link)
}

#[cfg(windows)]
fn make_link(target: &Path, link: &Path) -> io::Result<()> {
    if target.is_dir() {
        std::os::windows::fs::symlink_dir(target, link)
    } else {
        std::os::windows::fs::symlink_file(target, link)
    }
}

fn remove_link(link: &Path) -> io::Result<()> {
    // A directory link on Windows only goes away with remove_dir; a file link with remove_file.
    fs::remove_file(link).or_else(|_| fs::remove_dir(link))
}

fn remove_links_to_removed_entries(
    shadow_dir: &Path,
    installed_names: &[OsString],
) -> io::Result<()> {
    for entry in fs::read_dir(shadow_dir)? {
        let entry = entry?;
        if entry.file_type()?.is_symlink() && !installed_names.contains(&entry.file_name()) {
            remove_link(&entry.path())?;
        }
    }
    Ok(())
}

fn seed_writable_dir(install_copy: &Path, shadow_copy: &Path) -> io::Result<()> {
    if let Ok(existing) = fs::symlink_metadata(shadow_copy) {
        if !existing.is_symlink() {
            return Ok(());
        }
        remove_link(shadow_copy)?;
    }
    if !install_copy.is_dir() {
        return fs::create_dir_all(shadow_copy);
    }
    // Seeded beside the final name and renamed on success, so a failed copy never leaves a
    // half-seeded real dir that the next refresh would take for a finished one.
    let mut partial = shadow_copy.as_os_str().to_owned();
    partial.push(".seeding");
    let partial = PathBuf::from(partial);
    if partial.exists() {
        fs::remove_dir_all(&partial)?;
    }
    let seeded = copy_tree(install_copy, &partial).and_then(|()| fs::rename(&partial, shadow_copy));
    if seeded.is_err() {
        let _ = fs::remove_dir_all(&partial);
    }
    seeded
}

fn copy_tree(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let destination = to.join(entry.file_name());
        // Links are skipped: following one could loop or pull in a tree from outside the install.
        let kind = entry.file_type()?;
        if kind.is_dir() {
            copy_tree(&entry.path(), &destination)?;
        } else if kind.is_file() {
            fs::copy(entry.path(), &destination)?;
        }
    }
    Ok(())
}

fn copy_replacement(source: &Path, destination: &Path) -> io::Result<()> {
    // Copying onto a leftover link would write through it into the install.
    if fs::symlink_metadata(destination).is_ok_and(|existing| existing.is_symlink()) {
        remove_link(destination)?;
    }
    let hash_of = |path: &Path| {
        sha256_file(path)
            .map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", path.display())))
    };
    if destination.is_file() && hash_of(source)? == hash_of(destination)? {
        return Ok(());
    }
    fs::copy(source, destination)
        .map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", source.display())))?;
    Ok(())
}
