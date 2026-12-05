use crate::banner_art::ArtFocus;

const WHOLE_PICTURE: SeatArt = SeatArt {
    focus: ArtFocus { x: 0.5, y: 0.5 },
    height_share: 1.0,
    mirrored: false,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SeatFocus {
    pub x: f32,
    pub y: f32,
    pub height_share: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SeatCharacter {
    pub id: &'static str,
    pub focus: SeatFocus,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SeatArt {
    pub focus: ArtFocus,
    pub height_share: f32,
    pub mirrored: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SeatPicture {
    Portrait {
        character_id: &'static str,
        crop: SeatArt,
    },
    KeyArt(SeatArt),
}

impl SeatPicture {
    pub fn crop(&self) -> SeatArt {
        match self {
            SeatPicture::Portrait { crop, .. } | SeatPicture::KeyArt(crop) => *crop,
        }
    }

    fn mirror(&mut self) {
        match self {
            SeatPicture::Portrait { crop, .. } | SeatPicture::KeyArt(crop) => crop.mirrored = true,
        }
    }
}

/// The picture of each seat from the character on it (`None` for an open seat). A character with a bundled
/// image (`has_portrait`) shows it whole; any other shows the key art around its own focus. A seat whose
/// picture would equal an earlier, unmirrored seat's is mirrored.
pub fn seat_pictures(
    characters: &[Option<SeatCharacter>],
    has_portrait: impl Fn(&str) -> bool,
) -> Vec<SeatPicture> {
    let mut pictures: Vec<SeatPicture> = Vec::with_capacity(characters.len());
    for character in characters {
        let mut picture = unmirrored_picture(*character, &has_portrait);
        if pictures.contains(&picture) {
            picture.mirror();
        }
        pictures.push(picture);
    }
    pictures
}

fn unmirrored_picture(
    character: Option<SeatCharacter>,
    has_portrait: &impl Fn(&str) -> bool,
) -> SeatPicture {
    if let Some(character) = character
        && has_portrait(character.id)
    {
        return SeatPicture::Portrait {
            character_id: character.id,
            crop: WHOLE_PICTURE,
        };
    }
    SeatPicture::KeyArt(character.map_or(WHOLE_PICTURE, |character| SeatArt {
        focus: ArtFocus {
            x: character.focus.x,
            y: character.focus.y,
        },
        height_share: character.focus.height_share,
        mirrored: false,
    }))
}
