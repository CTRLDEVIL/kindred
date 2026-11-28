use kindred_hook::hook_marker::{HookMarker, marker_bytes, read_hook_marker};

const MARKER_TEXT: &str = "KINDRED-HOOK\0nier\0abc1234\0";
const MARKER_LEN: usize = MARKER_TEXT.len();

fn surrounded(marker: &[u8]) -> Vec<u8> {
    let mut bytes = b"MZ junk before \0\0".to_vec();
    bytes.extend_from_slice(marker);
    bytes.extend_from_slice(b"junk after\0");
    bytes
}

#[test]
fn a_marker_in_the_middle_of_a_file_is_read() {
    let bytes = surrounded(MARKER_TEXT.as_bytes());
    assert_eq!(
        read_hook_marker(&bytes),
        Some(HookMarker {
            game_id: "nier".to_owned(),
            build_commit: "abc1234".to_owned(),
        })
    );
}

#[test]
fn the_const_built_marker_bytes_read_back() {
    let bytes = marker_bytes::<MARKER_LEN>(MARKER_TEXT);
    assert_eq!(read_hook_marker(&bytes).unwrap().game_id, "nier");
}

#[test]
fn a_file_without_the_prefix_has_no_marker() {
    assert_eq!(read_hook_marker(b"MZ nothing to see\0"), None);
}

#[test]
fn a_truncated_marker_is_no_marker() {
    assert_eq!(read_hook_marker(b"KINDRED-HOOK\0nier\0abc"), None);
    assert_eq!(read_hook_marker(b"KINDRED-HOOK\0\0abc\0"), None);
}

#[test]
fn a_bare_prefix_before_the_real_marker_is_skipped() {
    let mut bytes = b"KINDRED-HOOK\0\x01\x02\0".to_vec();
    bytes.extend_from_slice(MARKER_TEXT.as_bytes());
    assert_eq!(read_hook_marker(&bytes).unwrap().build_commit, "abc1234");
}
