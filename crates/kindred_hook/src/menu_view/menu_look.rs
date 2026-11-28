use imgui::{StyleColor, StyleVar, Ui};
use kindred_ui_style::{rgba_to_f32, rgba_with_alpha};

use crate::menu_view::menu_sizes::{
    MENU_FRAME_PADDING_PX, MENU_GROUND_ALPHA, MENU_ITEM_INNER_SPACING_PX, MENU_ITEM_SPACING_PX,
    MENU_WINDOW_PADDING_PX,
};
use crate::menu_view::menu_theme::menu_palette;
use crate::menu_view::{MenuFont, with_menu_font};

const CLEAR: [u8; 4] = [0, 0, 0, 0];
const MENU_SCROLLBAR_WIDTH_PX: f32 = 6.0;
const MENU_SLIDER_GRAB_MIN_PX: f32 = 9.0;
const MENU_BORDER_PX: f32 = 1.0;

/// Draws `draw` in the launcher's look: the dark ground, sand ink, hairline borders and the running-text face.
/// Only what is drawn inside takes the look, so the HUD keeps its own.
pub fn with_menu_look<R>(ui: &Ui, draw: impl FnOnce() -> R) -> R {
    let palette = menu_palette();
    let colors = [
        (StyleColor::Text, palette.ink),
        (StyleColor::TextDisabled, palette.ink_muted),
        (
            StyleColor::WindowBg,
            rgba_with_alpha(palette.ground, MENU_GROUND_ALPHA),
        ),
        (StyleColor::ChildBg, CLEAR),
        (StyleColor::PopupBg, palette.band),
        (StyleColor::Border, palette.hairline_strong),
        (StyleColor::BorderShadow, CLEAR),
        (StyleColor::FrameBg, CLEAR),
        (StyleColor::FrameBgHovered, palette.hover_wash),
        (StyleColor::FrameBgActive, palette.hover_wash),
        (StyleColor::TitleBg, palette.ground),
        (StyleColor::TitleBgActive, palette.band),
        (StyleColor::TitleBgCollapsed, palette.ground),
        (StyleColor::ScrollbarBg, CLEAR),
        (StyleColor::ScrollbarGrab, palette.hairline_strong),
        (StyleColor::ScrollbarGrabHovered, palette.ink_muted),
        (StyleColor::ScrollbarGrabActive, palette.ink),
        (StyleColor::CheckMark, palette.ink),
        (StyleColor::SliderGrab, palette.ink_muted),
        (StyleColor::SliderGrabActive, palette.ink),
        (StyleColor::Button, CLEAR),
        (StyleColor::ButtonHovered, palette.hover_wash),
        (StyleColor::ButtonActive, palette.hard_shadow),
        (StyleColor::Header, palette.hover_wash),
        (StyleColor::HeaderHovered, palette.hover_wash),
        (StyleColor::HeaderActive, palette.hard_shadow),
        (StyleColor::Separator, palette.hairline_strong),
        (StyleColor::SeparatorHovered, palette.ink_muted),
        (StyleColor::SeparatorActive, palette.ink),
        (StyleColor::ResizeGrip, CLEAR),
        (StyleColor::ResizeGripHovered, palette.hairline_strong),
        (StyleColor::ResizeGripActive, palette.ink_muted),
        (StyleColor::TextSelectedBg, palette.hard_shadow),
        (StyleColor::NavHighlight, palette.ink),
    ];
    let color_tokens: Vec<_> = colors
        .into_iter()
        .map(|(slot, color)| ui.push_style_color(slot, rgba_to_f32(color)))
        .collect();
    let var_tokens = [
        StyleVar::WindowPadding(MENU_WINDOW_PADDING_PX),
        StyleVar::FramePadding(MENU_FRAME_PADDING_PX),
        StyleVar::ItemSpacing(MENU_ITEM_SPACING_PX),
        StyleVar::ItemInnerSpacing(MENU_ITEM_INNER_SPACING_PX),
        StyleVar::WindowBorderSize(MENU_BORDER_PX),
        StyleVar::FrameBorderSize(MENU_BORDER_PX),
        StyleVar::PopupBorderSize(MENU_BORDER_PX),
        StyleVar::ScrollbarSize(MENU_SCROLLBAR_WIDTH_PX),
        StyleVar::GrabMinSize(MENU_SLIDER_GRAB_MIN_PX),
        StyleVar::WindowRounding(0.0),
        StyleVar::FrameRounding(0.0),
        StyleVar::PopupRounding(0.0),
        StyleVar::ScrollbarRounding(0.0),
        StyleVar::GrabRounding(0.0),
    ]
    .map(|var| ui.push_style_var(var));
    let result = with_menu_font(ui, MenuFont::Body, draw);
    drop(var_tokens);
    drop(color_tokens);
    result
}
