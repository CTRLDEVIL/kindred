use eframe::egui::{
    Align, Area, Color32, Id, Key, Layout, Order, Rect, RichText, ScrollArea, Sense, Stroke,
    StrokeKind, Ui, UiBuilder, pos2, vec2,
};
use kindred_launcher_core::update::{ChangelogSection, short_commit};

use crate::launcher::{ChangelogPanel, Launcher, Session, UpdateState};
use crate::palette::{band, hairline, hairline_strong, hard_shadow, not_ready};
use crate::parts::{
    LINE_BUTTON_HEIGHT_PX, LineTone, draw_changelog_sections, draw_markdown, line_button,
    section_heading,
};
use crate::style::small_font;
use crate::theme::controls;

const PANEL_AREA_ID: &str = "update-changelog-panel";
const SCROLL_ID: &str = "update-changelog-body";
const UPDATE_LABEL: &str = "Update";
const SKIP_UPDATE_LABEL: &str = "Skip update";
const CLOSE_LABEL: &str = "Close";
const GAME_RUNNING_TEXT: &str = "Close the game first";
const BACKDROP_ALPHA: u8 = 160;
const PANEL_WIDTH_PX: f32 = 620.0;
const PANEL_HEIGHT_PX: f32 = 500.0;
const PANEL_MIN_WIDTH_PX: f32 = 340.0;
const PANEL_MIN_HEIGHT_PX: f32 = 260.0;
const PANEL_MARGIN_PX: f32 = 36.0;
const PANEL_PADDING_PX: f32 = 22.0;
const PANEL_SHADOW_OFFSET_PX: f32 = 5.0;
const HEADER_TO_BODY_GAP_PX: f32 = 12.0;
const BODY_TO_FOOTER_GAP_PX: f32 = 14.0;
const FOOTER_HEIGHT_PX: f32 = 44.0;
const FOOTER_TOP_PADDING_PX: f32 = 10.0;
const BUTTON_GAP_PX: f32 = 12.0;

enum PanelAction {
    None,
    Close,
    Skip,
    Apply,
}

struct PanelView {
    title: String,
    right_note: Option<String>,
    raw_changelog: Option<String>,
    sections: Vec<ChangelogSection>,
    offer_update: bool,
    can_apply: bool,
    blocked_note: Option<&'static str>,
}

pub fn draw_update_changelog_panel<S: Session>(ui: &mut Ui, launcher: &mut Launcher<S>) {
    let Some(view) = build_panel_view(launcher) else {
        return;
    };
    let ctx = ui.ctx().clone();
    let escape_pressed = ctx.input(|input| input.key_pressed(Key::Escape));
    let viewport = ctx.content_rect();
    let panel_rect = panel_rect_in(viewport);
    let mut action = PanelAction::None;

    let backdrop_clicked_outside_panel = Area::new(Id::unique(PANEL_AREA_ID))
        .order(Order::Foreground)
        .fixed_pos(viewport.min)
        .interactable(true)
        .show(&ctx, |ui| {
            let (rect, backdrop_response) = ui.allocate_exact_size(viewport.size(), Sense::click());
            ui.painter().rect_filled(
                rect,
                0.0,
                Color32::from_rgba_unmultiplied(0, 0, 0, BACKDROP_ALPHA),
            );
            ui.scope_builder(UiBuilder::new().max_rect(panel_rect), |ui| {
                let (rect, _) = ui.allocate_exact_size(panel_rect.size(), Sense::click());
                paint_panel_chrome(ui, rect);
                let inner = rect.shrink(PANEL_PADDING_PX);
                let footer_rect = Rect::from_min_max(
                    pos2(inner.left(), inner.bottom() - FOOTER_HEIGHT_PX),
                    inner.right_bottom(),
                );
                let mut body_top = inner.top();
                ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    section_heading(ui, &view.title, view.right_note.as_deref());
                    body_top = ui.cursor().top() + HEADER_TO_BODY_GAP_PX;
                });
                let body_bottom = (footer_rect.top() - BODY_TO_FOOTER_GAP_PX).max(body_top);
                let body_rect = Rect::from_min_max(
                    pos2(inner.left(), body_top),
                    pos2(inner.right(), body_bottom),
                );
                ui.scope_builder(UiBuilder::new().max_rect(body_rect), |ui| {
                    ScrollArea::vertical()
                        .id_salt(SCROLL_ID)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if let Some(raw) = &view.raw_changelog {
                                draw_markdown(ui, raw);
                            } else {
                                draw_changelog_sections(ui, &view.sections);
                            }
                        });
                });
                action = draw_footer(ui, footer_rect, &view);
            });
            backdrop_response.clicked()
                && !backdrop_response
                    .interact_pointer_pos()
                    .is_some_and(|pos| panel_rect.contains(pos))
        })
        .inner;

    if matches!(action, PanelAction::None)
        && !view.offer_update
        && (escape_pressed || backdrop_clicked_outside_panel)
    {
        action = PanelAction::Close;
    }

    match action {
        PanelAction::None => {}
        PanelAction::Close => launcher.close_changelog_panel(),
        PanelAction::Skip => {
            launcher.skip_available_update();
        }
        PanelAction::Apply => {
            launcher.apply_changelog_update(&ctx);
        }
    }
}

fn build_panel_view<S: Session>(launcher: &Launcher<S>) -> Option<PanelView> {
    match (
        launcher.updater.changelog_panel,
        &launcher.updater.state,
        &launcher.updater.whats_new,
    ) {
        (Some(ChangelogPanel::Available { install_mod }), UpdateState::Available(update), _) => {
            let has_version = update
                .manifest
                .version
                .as_deref()
                .map(str::trim)
                .is_some_and(|version| !version.is_empty());
            let blocked = install_mod && launcher.any_game_running;
            Some(PanelView {
                title: format!("Update {}", update.manifest.build_name()),
                right_note: has_version.then(|| short_commit(&update.manifest.commit).to_owned()),
                raw_changelog: update.manifest.changelog.clone(),
                sections: update.manifest.changelog_sections(),
                offer_update: true,
                can_apply: !blocked,
                blocked_note: blocked.then_some(GAME_RUNNING_TEXT),
            })
        }
        (Some(ChangelogPanel::WhatsNew), _, Some(whats_new)) => Some(PanelView {
            title: whats_new.title(),
            right_note: (!whats_new.commit.is_empty())
                .then(|| short_commit(&whats_new.commit).to_owned()),
            raw_changelog: whats_new.changelog.clone(),
            sections: whats_new.sections(),
            offer_update: false,
            can_apply: false,
            blocked_note: None,
        }),
        _ => None,
    }
}

pub(super) fn panel_rect_in(viewport: Rect) -> Rect {
    let max_width = (viewport.width() - 2.0 * PANEL_MARGIN_PX).max(PANEL_MIN_WIDTH_PX);
    let max_height = (viewport.height() - 2.0 * PANEL_MARGIN_PX).max(PANEL_MIN_HEIGHT_PX);
    let size = vec2(
        PANEL_WIDTH_PX.min(max_width),
        PANEL_HEIGHT_PX.min(max_height),
    );
    Rect::from_center_size(viewport.center(), size)
}

pub(super) fn paint_panel_chrome(ui: &Ui, rect: Rect) {
    let style = controls();
    let painter = ui.painter();
    if style.shows_shadow() {
        painter.rect_filled(
            rect.translate(vec2(PANEL_SHADOW_OFFSET_PX, PANEL_SHADOW_OFFSET_PX)),
            style.corner_radius_px,
            hard_shadow(),
        );
    }
    painter.rect_filled(rect, style.corner_radius_px, band());
    painter.rect_stroke(
        rect,
        style.corner_radius_px,
        Stroke::new(style.border_width_px, hairline_strong()),
        StrokeKind::Inside,
    );
}

fn draw_footer(ui: &mut Ui, footer_rect: Rect, view: &PanelView) -> PanelAction {
    ui.painter().hline(
        footer_rect.x_range(),
        footer_rect.top() + 0.5,
        Stroke::new(1.0, hairline()),
    );
    let content_rect = Rect::from_min_max(
        pos2(
            footer_rect.left(),
            footer_rect.top() + FOOTER_TOP_PADDING_PX,
        ),
        footer_rect.right_bottom(),
    );
    let mut action = PanelAction::None;
    ui.scope_builder(UiBuilder::new().max_rect(content_rect), |ui| {
        ui.horizontal(|ui| {
            if let Some(note) = view.blocked_note {
                ui.label(RichText::new(note).font(small_font()).color(not_ready()));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = BUTTON_GAP_PX;
                if view.offer_update
                    && line_button(
                        ui,
                        UPDATE_LABEL,
                        LineTone::Warm,
                        LINE_BUTTON_HEIGHT_PX,
                        None,
                        view.can_apply,
                    )
                    .clicked()
                {
                    action = PanelAction::Apply;
                }
                let (dismiss_label, dismiss_action) = if view.offer_update {
                    (SKIP_UPDATE_LABEL, PanelAction::Skip)
                } else {
                    (CLOSE_LABEL, PanelAction::Close)
                };
                if line_button(
                    ui,
                    dismiss_label,
                    LineTone::Plain,
                    LINE_BUTTON_HEIGHT_PX,
                    None,
                    true,
                )
                .clicked()
                {
                    action = dismiss_action;
                }
            });
        });
    });
    action
}
