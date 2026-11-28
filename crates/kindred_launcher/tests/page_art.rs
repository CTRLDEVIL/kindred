use eframe::egui::{Color32, ColorImage, Context, FontFamily};
use kindred_launcher::home::{BannerArtState, BannerArtStore};
use kindred_launcher::style::{medium_family, title_family_or};
use kindred_launcher::theme::set_theme;
use kindred_ui_style::KINDRED_THEME;

const BANNER_SIDE_PX: usize = 8;
const GAME_ID: &str = "page-art-game";

#[test]
fn an_unregistered_game_has_no_page_art() {
    let mut store = BannerArtStore::default();
    assert!(matches!(
        store.state(&Context::default(), GAME_ID),
        BannerArtState::Pending
    ));
}

#[test]
fn a_registered_banner_becomes_ready_and_a_registered_none_stays_missing() {
    let ctx = Context::default();
    let mut store = BannerArtStore::default();
    let image = ColorImage::new(
        [BANNER_SIDE_PX, BANNER_SIDE_PX],
        vec![Color32::GRAY; BANNER_SIDE_PX * BANNER_SIDE_PX],
    );
    store.insert_image(GAME_ID, Some(image));
    assert!(matches!(
        store.state(&ctx, GAME_ID),
        BannerArtState::Ready(_)
    ));
    store.insert_image(GAME_ID, None);
    assert!(matches!(
        store.state(&ctx, GAME_ID),
        BannerArtState::Missing
    ));
}

#[test]
fn titles_keep_their_own_font_when_the_theme_sets_no_display_face() {
    set_theme(&KINDRED_THEME);
    assert_eq!(title_family_or(medium_family()), medium_family());
    assert_eq!(
        title_family_or(FontFamily::Proportional),
        FontFamily::Proportional
    );
}
