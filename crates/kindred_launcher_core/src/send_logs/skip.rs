use std::io::Read;
use std::path::Path;

use crate::send_logs::{BINARY_FILE_EXTENSIONS, SECRET_FILE_EXTENSIONS, SECRET_NAME_PARTS};

pub fn secret_name_reason(name: &str) -> Option<&'static str> {
    let lower = name.to_ascii_lowercase();
    if SECRET_NAME_PARTS.iter().any(|part| lower.contains(part)) {
        return Some("secret name");
    }
    let extension = extension_of(&lower)?;
    SECRET_FILE_EXTENSIONS
        .contains(&extension.as_str())
        .then_some("key file")
}

pub fn binary_extension_reason(name: &str) -> Option<&'static str> {
    let extension = extension_of(&name.to_ascii_lowercase())?;
    BINARY_FILE_EXTENSIONS
        .contains(&extension.as_str())
        .then_some("binary")
}

fn extension_of(lower_name: &str) -> Option<String> {
    Path::new(lower_name)
        .extension()
        .map(|extension| extension.to_string_lossy().into_owned())
}

pub fn executable_magic_reason(path: &Path) -> Option<&'static str> {
    let mut head = [0_u8; 4];
    std::fs::File::open(path).ok()?.read_exact(&mut head).ok()?;
    (head == ELF_MAGIC || head[..2] == PE_MAGIC).then_some("binary")
}

const ELF_MAGIC: [u8; 4] = [0x7f, b'E', b'L', b'F'];
const PE_MAGIC: [u8; 2] = *b"MZ";
