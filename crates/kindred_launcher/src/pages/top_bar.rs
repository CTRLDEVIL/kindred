use eframe::egui::text::LayoutJob;
use eframe::egui::{
    Align2, FontId, Id, Rect, Response, Role, Sense, Stroke, Ui, UiBuilder, WidgetInfo, pos2, vec2,
};

use crate::launcher::{Launcher, Screen, Session, UpdateState};
use crate::motion::sweep_toward;
use crate::pages::game_title::game_title_job;
use crate::pages::split_title::SplitTitle;
use crate::palette::{hairline_strong, hover_wash, ink, ink_muted, ink_on_sand, not_ready};
use crate::parts::{
    caps_galley, paint_in_two_inks, paint_sweep_fill, paint_triangle_left, spaced_job, text_control,
};
use crate::setup::{identity, window_title};
use crate::style::{light_family, serif_family, title_family_or};
use crate::theme::{controls, theme};
use kindred_launcher_core::GameProfile;
use kindred_ui_style::BarTitleFont;

pub const TOP_BAR_HEIGHT_PX: f32 = 60.0;
const BACK_TRIANGLE_WIDTH_PX: f32 = 7.0;
const BACK_TRIANGLE_TO_TEXT_PX: f32 = 9.0;
const BACK_RIGHT_PADDING_PX: f32 = 22.0;
const BACK_DIVIDER_HEIGHT_PX: f32 = 28.0;
const TITLE_LEFT_GAP_PX: f32 = 22.0;
const TITLE_COLUMN_WIDTH_PX: f32 = 300.0;
const TITLE_TO_TABS_MIN_GAP_PX: f32 = 24.0;
const TOP_BAR_GARAMOND_TITLE_PX: f32 = 28.0;
const TOP_BAR_CAPS_TITLE_PX: f32 = 22.0;
const TAB_HEIGHT_PX: f32 = 32.0;
const TAB_GAP_PX: f32 = 6.0;
const TAB_SIDE_PADDING_PX: f32 = 18.0;
const TAB_SHADOW_OFFSET_PX: f32 = 3.0;
const LAUNCHER_VERSION_PREFIX: &str = "Launcher ";
const TAB_SWEEP_SALT: &str = "tab-sweep";
const LOGS_LABEL: &str = "Logs";
const DOWNLOADS_LABEL: &str = "Downloads";
const LOGS_DIVIDER_GAP_PX: f32 = 22.0;
const LOGS_DIVIDER_HEIGHT_PX: f32 = 28.0;

pub(super) fn draw_home_bar<S: Session>(ui: &mut Ui, launcher: &mut Launcher<S>) {
    let rect = ui.max_rect();
    let middle = rect.center().y;
    let (logs_clicked, logs_rect) = bar_link(ui, LOGS_LABEL, rect.right(), middle);
    if logs_clicked {
        launcher.screen = Screen::Logs;
    }
    let mut divider_x = paint_bar_divider(ui, logs_rect.left(), middle);
    if launcher.has_downloads() {
        let (clicked, downloads_rect) =
            bar_link(ui, DOWNLOADS_LABEL, divider_x - LOGS_DIVIDER_GAP_PX, middle);
        if clicked {
            let ctx = ui.ctx().clone();
            launcher.open_downloads(&ctx);
        }
        divider_x = paint_bar_divider(ui, downloads_rect.left(), middle);
    }
    if let UpdateState::Available(update) = &launcher.updater.state {
        let label = format!("Update {}", update.manifest.build_name());
        let (clicked, update_rect) =
            bar_update_link(ui, &label, divider_x - LOGS_DIVIDER_GAP_PX, middle);
        if clicked {
            launcher.open_update_changelog(false);
        }
        divider_x = paint_bar_divider(ui, update_rect.left(), middle);
    }
    let painter = ui.painter();
    let title = painter.layout_job(bar_title_job(window_title()));
    painter.galley(
        pos2(rect.left(), middle - title.size().y / 2.0),
        title,
        ink(),
    );
    let version = caps_galley(
        painter,
        &format!("{LAUNCHER_VERSION_PREFIX}{}", identity().launcher_version),
        ink_muted(),
    );
    let at = Align2::RIGHT_CENTER
        .anchor_size(
            pos2(divider_x - LOGS_DIVIDER_GAP_PX, middle),
            version.size(),
        )
        .min;
    painter.galley(at, version, ink_muted());
}

pub(super) fn draw_logs_bar<S: Session>(ui: &mut Ui, launcher: &mut Launcher<S>) {
    draw_back_bar(ui, launcher, LOGS_LABEL);
}

pub(super) fn draw_downloads_bar<S: Session>(ui: &mut Ui, launcher: &mut Launcher<S>) {
    draw_back_bar(ui, launcher, DOWNLOADS_LABEL);
}

fn bar_link(ui: &mut Ui, label: &str, right: f32, middle: f32) -> (bool, Rect) {
    let galley = caps_galley(ui.painter(), label, ink());
    let rect = Align2::RIGHT_CENTER.anchor_size(pos2(right, middle), galley.size());
    let clicked = ui
        .scope_builder(UiBuilder::new().max_rect(rect), |ui| {
            text_control(ui, label, true).clicked()
        })
        .inner;
    (clicked, rect)
}

fn bar_update_link(ui: &mut Ui, label: &str, right: f32, middle: f32) -> (bool, Rect) {
    let size = caps_galley(ui.painter(), label, not_ready()).size();
    let rect = Align2::RIGHT_CENTER.anchor_size(pos2(right, middle), size);
    let clicked = ui
        .scope_builder(UiBuilder::new().max_rect(rect), |ui| {
            let (rect, response) = ui.allocate_exact_size(size, Sense::click());
            response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
            let color = if response.hovered() {
                ink()
            } else {
                not_ready()
            };
            let galley = caps_galley(ui.painter(), label, color);
            ui.painter().galley(rect.min, galley, color);
            response.clicked()
        })
        .inner;
    (clicked, rect)
}

fn paint_bar_divider(ui: &Ui, link_left: f32, middle: f32) -> f32 {
    let divider_x = link_left - LOGS_DIVIDER_GAP_PX;
    ui.painter().vline(
        divider_x + 0.5,
        middle - LOGS_DIVIDER_HEIGHT_PX / 2.0..=middle + LOGS_DIVIDER_HEIGHT_PX / 2.0,
        Stroke::new(1.0, hairline_strong()),
    );
    divider_x
}

fn draw_back_bar<S: Session>(ui: &mut Ui, launcher: &mut Launcher<S>, title: &str) {
    let rect = ui.max_rect();
    let middle = rect.center().y;
    let back = back_button(ui, rect.left(), middle);
    if back.clicked() {
        launcher.go_home();
    }
    let title = ui.painter().layout_job(bar_title_job(title));
    ui.painter().galley(
        pos2(
            back.rect.right() + TITLE_LEFT_GAP_PX,
            middle - title.size().y / 2.0,
        ),
        title,
        ink(),
    );
}

pub fn draw_tab_bar<S: Session, T: Copy + PartialEq>(
    ui: &mut Ui,
    tab: &mut T,
    launcher: &mut Launcher<S>,
    shown: &[(T, &str)],
) {
    let rect = ui.max_rect();
    let middle = rect.center().y;
    let back = back_button(ui, rect.left(), middle);
    if back.clicked() {
        launcher.go_home();
    }
    let tabs_width = tabs_width(ui, shown);
    let title_left = back.rect.right() + TITLE_LEFT_GAP_PX;
    let look = theme().look_of(launcher.profile.game_id());
    let face = look.title_face;
    let split = look
        .title_words
        .map(|words| SplitTitle::layout(ui.painter(), words));
    let title = ui.painter().layout_job(game_title_job(
        launcher.profile.display_name(),
        face,
        TOP_BAR_GARAMOND_TITLE_PX,
        TOP_BAR_CAPS_TITLE_PX,
        ink(),
        theme().title_extra_letter_spacing_px,
    ));
    let room_for_title = rect.right() - tabs_width - title_left;
    let title_width = split.as_ref().map_or(title.size().x, SplitTitle::width);
    let title_column = TITLE_COLUMN_WIDTH_PX
        .min(room_for_title)
        .max(title_width + TITLE_TO_TABS_MIN_GAP_PX);
    let title_rect = Rect::from_min_max(
        pos2(title_left, rect.top()),
        pos2(
            title_left + title_column - TITLE_TO_TABS_MIN_GAP_PX / 2.0,
            rect.bottom(),
        ),
    );
    let title_top = middle - title.size().y / 2.0;
    let title_painter = ui.painter().with_clip_rect(title_rect);
    match &split {
        Some(split) => split.paint(&title_painter, title_left, middle),
        None => {
            title_painter.galley(pos2(title_left, title_top), title, ink());
        }
    }
    let tabs_rect = Rect::from_min_size(
        pos2(title_left + title_column, middle - TAB_HEIGHT_PX / 2.0),
        vec2(tabs_width, TAB_HEIGHT_PX),
    );
    ui.scope_builder(UiBuilder::new().max_rect(tabs_rect), |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = TAB_GAP_PX;
            for &(value, label) in shown {
                if tab_button(ui, label, *tab == value).clicked() {
                    *tab = value;
                }
            }
        });
    });
}

fn back_button(ui: &mut Ui, left: f32, middle: f32) -> Response {
    let galley = caps_galley(ui.painter(), "Home", ink());
    let width =
        BACK_TRIANGLE_WIDTH_PX + BACK_TRIANGLE_TO_TEXT_PX + galley.size().x + BACK_RIGHT_PADDING_PX;
    let rect = Rect::from_min_size(
        pos2(left, middle - BACK_DIVIDER_HEIGHT_PX / 2.0),
        vec2(width, BACK_DIVIDER_HEIGHT_PX),
    );
    let response = ui.interact(rect, Id::unique("top-bar-back-home"), Sense::click());
    let color = ink();
    let painter = ui.painter();
    if response.hovered() {
        painter.rect_filled(rect, 0.0, hover_wash());
    }
    paint_triangle_left(painter, pos2(left, middle), color);
    let text_left = left + BACK_TRIANGLE_WIDTH_PX + BACK_TRIANGLE_TO_TEXT_PX;
    painter.galley(
        pos2(text_left, middle - galley.size().y / 2.0),
        galley,
        color,
    );
    painter.vline(
        rect.right() - 0.5,
        rect.y_range(),
        Stroke::new(1.0, hairline_strong()),
    );
    response
}

fn tabs_width<T>(ui: &Ui, shown: &[(T, &str)]) -> f32 {
    let gaps = TAB_GAP_PX * shown.len().saturating_sub(1) as f32;
    shown
        .iter()
        .map(|(_, label)| {
            caps_galley(ui.painter(), label, ink()).size().x + 2.0 * TAB_SIDE_PADDING_PX
        })
        .sum::<f32>()
        + gaps
}

fn tab_button(ui: &mut Ui, label: &str, selected: bool) -> Response {
    let galley = caps_galley(ui.painter(), label, ink());
    let size = vec2(galley.size().x + 2.0 * TAB_SIDE_PADDING_PX, TAB_HEIGHT_PX);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let sweep = sweep_toward(ui, response.id.with(TAB_SWEEP_SALT), selected);
    let painter = ui.painter();
    let text_at = rect.center() - galley.size() / 2.0;
    let covered = paint_sweep_fill(painter, rect, sweep, TAB_SHADOW_OFFSET_PX);
    let rest_ink = if response.hovered() || selected {
        ink()
    } else {
        ink_muted()
    };
    paint_in_two_inks(painter, rect, covered, |painter, on_sand| {
        let ink = if on_sand { ink_on_sand() } else { rest_ink };
        painter.galley_with_override_text_color(text_at, galley.clone(), ink);
    });
    response
}

fn bar_title_job(text: &str) -> LayoutJob {
    let style = controls().bar_title;
    let family = title_family_or(match style.font {
        BarTitleFont::Light => light_family(),
        BarTitleFont::Serif => serif_family(),
    });
    spaced_job(
        &style.title_text(text),
        FontId::new(style.size_px, family),
        ink(),
        style.spacing_em,
    )
}
