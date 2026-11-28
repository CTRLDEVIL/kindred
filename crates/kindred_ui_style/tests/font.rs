use kindred_ui_style::{SANS_MEDIUM_FONT_BYTES, SANS_REGULAR_FONT_BYTES};

#[test]
fn the_shared_sans_faces_are_opentype_files() {
    for face in [SANS_REGULAR_FONT_BYTES, SANS_MEDIUM_FONT_BYTES] {
        assert!(face.starts_with(b"OTTO"));
    }
}
