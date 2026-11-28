#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArtFocus {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BannerFacts {
    pub tags: &'static [&'static str],
    pub focus: ArtFocus,
}
