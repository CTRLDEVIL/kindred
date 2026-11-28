use super::HOOK_MARKER_PREFIX;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HookMarker {
    pub game_id: String,
    pub build_commit: String,
}

pub fn read_hook_marker(dll_bytes: &[u8]) -> Option<HookMarker> {
    let prefix = HOOK_MARKER_PREFIX.as_bytes();
    dll_bytes
        .windows(prefix.len())
        .enumerate()
        .filter(|(_, window)| *window == prefix)
        .find_map(|(start, _)| parse_after_prefix(&dll_bytes[start + prefix.len()..]))
}

fn parse_after_prefix(rest: &[u8]) -> Option<HookMarker> {
    let mut fields = rest.split(|byte| *byte == 0);
    let game_id = printable_field(fields.next()?)?;
    let build_commit = printable_field(fields.next()?)?;
    fields.next()?;
    Some(HookMarker {
        game_id,
        build_commit,
    })
}

fn printable_field(field: &[u8]) -> Option<String> {
    let printable = !field.is_empty() && field.iter().all(|byte| byte.is_ascii_graphic());
    printable.then(|| String::from_utf8_lossy(field).into_owned())
}
