use std::sync::Arc;

use eframe::egui::{
    Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, RichText, Stroke, Style,
    TextStyle, Theme, ThemePreference, Vec2, Visuals,
};

use kindred_ui_style::{
    BODY_FONT_SIZE_PX, CAPS_FONT_SIZE_PX, SANS_LIGHT_FONT_BYTES, SANS_MEDIUM_FONT_BYTES,
    SANS_REGULAR_FONT_BYTES,
};

use crate::palette;
use crate::theme::theme;

const SANS_REGULAR_FONT_NAME: &str = "Noto Sans JP Latin";
const SANS_LIGHT_FONT_NAME: &str = "Noto Sans JP Latin Light";
const SANS_MEDIUM_FONT_NAME: &str = "Noto Sans JP Latin Medium";
const PATH_SIZE_PX: f32 = 13.0;
const MONOSPACE_SIZE_PX: f32 = 13.0;
const BORDER_WIDTH_PX: f32 = 1.0;
const ITEM_SPACING_PX: Vec2 = Vec2::new(8.0, 6.0);
const BUTTON_PADDING_PX: Vec2 = Vec2::new(16.0, 6.0);
const INTERACT_HEIGHT_PX: f32 = 28.0;

pub fn launcher_visuals() -> Visuals {
    let mut visuals = Visuals::dark();
    visuals.panel_fill = palette::ground();
    visuals.window_fill = palette::band();
    visuals.window_stroke = Stroke::new(BORDER_WIDTH_PX, palette::hairline_strong());
    visuals.extreme_bg_color = palette::band();
    visuals.faint_bg_color = palette::band();
    visuals.code_bg_color = palette::band();
    visuals.override_text_color = Some(palette::ink());
    visuals.warn_fg_color = palette::not_ready();
    visuals.error_fg_color = palette::not_ready();
    visuals.hyperlink_color = palette::sand();
    visuals.selection.bg_fill = palette::hard_shadow();
    visuals.selection.stroke = Stroke::new(BORDER_WIDTH_PX, palette::sand());
    visuals.window_corner_radius = CornerRadius::ZERO;
    visuals.menu_corner_radius = CornerRadius::ZERO;
    visuals.window_shadow.offset = [5, 5];
    visuals.window_shadow.blur = 0;
    visuals.window_shadow.spread = 0;
    visuals.window_shadow.color = palette::hard_shadow();
    visuals.popup_shadow = visuals.window_shadow;
    let states = [
        (
            &mut visuals.widgets.noninteractive,
            palette::ground(),
            palette::hairline(),
        ),
        (
            &mut visuals.widgets.inactive,
            palette::band(),
            palette::ink_muted(),
        ),
        (
            &mut visuals.widgets.hovered,
            palette::hover_wash(),
            palette::ink(),
        ),
        (
            &mut visuals.widgets.active,
            palette::hard_shadow(),
            palette::ink(),
        ),
        (&mut visuals.widgets.open, palette::band(), palette::ink()),
    ];
    for (widget, fill, border) in states {
        widget.corner_radius = CornerRadius::ZERO;
        widget.weak_bg_fill = fill;
        widget.bg_fill = fill;
        widget.bg_stroke = Stroke::new(BORDER_WIDTH_PX, border);
        widget.fg_stroke = Stroke::new(BORDER_WIDTH_PX, palette::ink());
        widget.expansion = 0.0;
    }
    visuals
}

pub fn serif_family() -> FontFamily {
    FontFamily::Name(theme().serif_face.family_name.into())
}

pub fn title_family_or(fallback: FontFamily) -> FontFamily {
    theme()
        .display_family_name()
        .map_or(fallback, |name| FontFamily::Name(name.into()))
}

pub fn light_family() -> FontFamily {
    FontFamily::Name(SANS_LIGHT_FONT_NAME.into())
}

pub fn medium_family() -> FontFamily {
    FontFamily::Name(SANS_MEDIUM_FONT_NAME.into())
}

pub fn display_family() -> FontFamily {
    title_family_or(medium_family())
}

pub fn strong_family() -> FontFamily {
    theme().text_strong_face.map_or_else(medium_family, |face| {
        FontFamily::Name(face.family_name.into())
    })
}

/// A small heading for pages not yet drawn with the section heading: medium capitals.
pub fn heading_text(text: impl Into<String>) -> RichText {
    RichText::new(text.into().to_uppercase()).font(FontId::new(
        CAPS_FONT_SIZE_PX,
        title_family_or(medium_family()),
    ))
}

pub fn body_font() -> FontId {
    FontId::proportional(BODY_FONT_SIZE_PX)
}

pub fn caps_font() -> FontId {
    FontId::proportional(CAPS_FONT_SIZE_PX)
}

pub fn small_font() -> FontId {
    FontId::proportional(PATH_SIZE_PX)
}

pub fn apply_launcher_look(ctx: &Context) {
    install_launcher_fonts(ctx);
    ctx.set_theme(ThemePreference::Dark);
    ctx.set_visuals_of(Theme::Dark, launcher_visuals());
    ctx.all_styles_mut(apply_launcher_spacing);
}

fn install_launcher_fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    let faces = [
        (theme().serif_face.family_name, theme().serif_face.bytes),
        (SANS_REGULAR_FONT_NAME, SANS_REGULAR_FONT_BYTES),
        (SANS_LIGHT_FONT_NAME, SANS_LIGHT_FONT_BYTES),
        (SANS_MEDIUM_FONT_NAME, SANS_MEDIUM_FONT_BYTES),
    ];
    let extra_faces = [
        theme().display_face,
        theme().text_face,
        theme().text_strong_face,
    ];
    let extra = extra_faces
        .into_iter()
        .flatten()
        .map(|face| (face.family_name, face.bytes));
    for (name, bytes) in faces.into_iter().chain(extra) {
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    }
    // Every named face falls back to the default proportional list for glyphs the Latin subset lacks.
    let fallback = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let display_entry = theme()
        .display_family_name()
        .map(|name| (title_family_or(FontFamily::Proportional), name));
    let text_name = theme().text_face.map(|face| face.family_name);
    let named = [
        (serif_family(), theme().serif_face.family_name),
        (light_family(), text_name.unwrap_or(SANS_LIGHT_FONT_NAME)),
        (medium_family(), text_name.unwrap_or(SANS_MEDIUM_FONT_NAME)),
    ];
    let strong_family_entry = theme()
        .text_strong_face
        .map(|face| (strong_family(), face.family_name));
    for (family, name) in named
        .into_iter()
        .chain(display_entry)
        .chain(strong_family_entry)
    {
        let mut list = vec![name.to_owned()];
        list.extend(fallback.iter().cloned());
        fonts.families.insert(family, list);
    }
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, text_name.unwrap_or(SANS_REGULAR_FONT_NAME).to_owned());
    ctx.set_fonts(fonts);
}

fn apply_launcher_spacing(style: &mut Style) {
    style.spacing.item_spacing = ITEM_SPACING_PX;
    style.spacing.button_padding = BUTTON_PADDING_PX;
    style.spacing.interact_size.y = INTERACT_HEIGHT_PX;
    style.text_styles = [
        (TextStyle::Small, small_font()),
        (TextStyle::Body, body_font()),
        (TextStyle::Button, caps_font()),
        (
            TextStyle::Heading,
            FontId::new(CAPS_FONT_SIZE_PX, medium_family()),
        ),
        (TextStyle::Monospace, FontId::monospace(MONOSPACE_SIZE_PX)),
    ]
    .into();
}
