use kindred_launcher_core::banner_art::{
    ArtFocus, SeatCharacter, SeatFocus, SeatPicture, crop_share_around_focus, seat_pictures,
};

const KEY_ART_SIZE: (f32, f32) = (1920.0, 620.0);
const SEAT_AREA_SIZE: (f32, f32) = (300.0, 400.0);
const FIRST_FOCUS: SeatFocus = SeatFocus {
    x: 0.3,
    y: 0.5,
    height_share: 0.8,
};
const SECOND_FOCUS: SeatFocus = SeatFocus {
    x: 0.7,
    y: 0.5,
    height_share: 0.8,
};
const FIRST: SeatCharacter = SeatCharacter {
    id: "first",
    focus: FIRST_FOCUS,
};
const SECOND: SeatCharacter = SeatCharacter {
    id: "second",
    focus: SECOND_FOCUS,
};
const SAME_AS_FIRST: SeatCharacter = SeatCharacter {
    id: "twin",
    focus: FIRST_FOCUS,
};
const EPSILON: f32 = 0.0001;

fn nothing_bundled(_: &str) -> bool {
    false
}

#[test]
fn a_seat_crop_keeps_its_share_of_the_height_around_its_focus() {
    let crop = crop_share_around_focus(
        KEY_ART_SIZE,
        SEAT_AREA_SIZE,
        ArtFocus { x: 0.5, y: 0.5 },
        0.5,
    );
    assert!((crop.max_v - crop.min_v - 0.5).abs() < EPSILON);
    assert!(((crop.min_v + crop.max_v) / 2.0 - 0.5).abs() < EPSILON);
    assert!(((crop.min_u + crop.max_u) / 2.0 - 0.5).abs() < EPSILON);
    let shown_width = (crop.max_u - crop.min_u) * KEY_ART_SIZE.0;
    let shown_height = (crop.max_v - crop.min_v) * KEY_ART_SIZE.1;
    assert!((shown_width / shown_height - SEAT_AREA_SIZE.0 / SEAT_AREA_SIZE.1).abs() < EPSILON);
}

#[test]
fn a_seat_crop_near_the_edge_stays_inside_the_picture() {
    let crop = crop_share_around_focus(
        KEY_ART_SIZE,
        SEAT_AREA_SIZE,
        ArtFocus { x: 0.0, y: 1.0 },
        0.5,
    );
    assert!(crop.min_u.abs() < EPSILON);
    assert!((crop.max_v - 1.0).abs() < EPSILON);
}

#[test]
fn a_seat_without_a_character_shows_the_whole_picture() {
    let pictures = seat_pictures(&[None], nothing_bundled);
    let crop = pictures[0].crop();
    assert_eq!(crop.focus, ArtFocus { x: 0.5, y: 0.5 });
    assert!((crop.height_share - 1.0).abs() < EPSILON);
    assert!(!crop.mirrored);
}

#[test]
fn a_seat_takes_its_character_focus_and_height_share() {
    let pictures = seat_pictures(&[Some(FIRST), Some(SECOND)], nothing_bundled);
    assert_eq!(pictures[0].crop().focus, ArtFocus { x: 0.3, y: 0.5 });
    assert_eq!(pictures[1].crop().focus, ArtFocus { x: 0.7, y: 0.5 });
    assert!((pictures[0].crop().height_share - 0.8).abs() < EPSILON);
    assert!(!pictures[0].crop().mirrored && !pictures[1].crop().mirrored);
}

#[test]
fn a_second_seat_with_the_same_crop_is_mirrored() {
    let pictures = seat_pictures(&[Some(FIRST), Some(SAME_AS_FIRST)], nothing_bundled);
    assert!(!pictures[0].crop().mirrored);
    assert!(pictures[1].crop().mirrored);
    let both_open = seat_pictures(&[None, None], nothing_bundled);
    assert!(both_open[1].crop().mirrored);
}

#[test]
fn a_bundled_portrait_wins_over_the_key_art_crop() {
    let pictures = seat_pictures(&[Some(FIRST), Some(SECOND)], |id| id == "second");
    assert!(matches!(pictures[0], SeatPicture::KeyArt(_)));
    assert!(matches!(
        pictures[1],
        SeatPicture::Portrait {
            character_id: "second",
            ..
        }
    ));
}
