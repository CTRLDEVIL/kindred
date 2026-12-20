use eframe::egui::{FontId, Frame, Margin, RichText, ScrollArea, Sense, Stroke, Ui, pos2, vec2};
use kindred_launcher_core::update::{ChangelogItem, ChangelogSection};
use kindred_ui_style::{BODY_FONT_SIZE_PX, CAPS_FONT_SIZE_PX};

use crate::palette::{band, hairline, ink, ink_muted};
use crate::parts::{label_job, paint_square};
use crate::style::{CAPS_LETTER_SPACING_EM, body_font, strong_family};
use crate::theme::controls;

const NO_CHANGES_TEXT: &str = "No listed changes";
const DETAILS_LINK_LABEL: &str = "details";
const SECTION_GAP_PX: f32 = 12.0;
const HEADING_TO_RULE_GAP_PX: f32 = 4.0;
const RULE_TO_ITEMS_GAP_PX: f32 = 6.0;
const ITEM_GAP_PX: f32 = 5.0;
const BULLET_GUTTER_PX: f32 = 14.0;
const BULLET_SQUARE_PX: f32 = 4.0;
const BULLET_CENTER_Y_PX: f32 = BODY_FONT_SIZE_PX * 0.6;
const BOX_PADDING_X_PX: i8 = 12;
const BOX_PADDING_Y_PX: i8 = 10;

pub fn draw_changelog_sections(ui: &mut Ui, sections: &[ChangelogSection]) {
    ui.spacing_mut().item_spacing.y = 0.0;
    if sections.is_empty() {
        ui.label(
            RichText::new(NO_CHANGES_TEXT)
                .font(body_font())
                .color(ink_muted()),
        );
        return;
    }
    for (index, section) in sections.iter().enumerate() {
        if index > 0 {
            ui.add_space(SECTION_GAP_PX);
        }
        if let Some(heading) = &section.heading {
            draw_section_heading(ui, heading);
            ui.add_space(RULE_TO_ITEMS_GAP_PX);
        }
        for (item_index, item) in section.items.iter().enumerate() {
            if item_index > 0 {
                ui.add_space(ITEM_GAP_PX);
            }
            draw_changelog_item(ui, item);
        }
    }
}

pub fn changelog_box(ui: &mut Ui, id_salt: &str, max_height: f32, sections: &[ChangelogSection]) {
    let style = controls();
    Frame::NONE
        .fill(band())
        .stroke(Stroke::new(style.border_width_px, hairline()))
        .corner_radius(style.corner_radius_px)
        .inner_margin(Margin::symmetric(BOX_PADDING_X_PX, BOX_PADDING_Y_PX))
        .show(ui, |ui| {
            ScrollArea::vertical()
                .id_salt(id_salt)
                .max_height(max_height)
                .auto_shrink([false, true])
                .show(ui, |ui| draw_changelog_sections(ui, sections));
        });
}

fn draw_section_heading(ui: &mut Ui, heading: &str) {
    let font = FontId::new(CAPS_FONT_SIZE_PX, strong_family());
    ui.label(label_job(heading, font, ink(), CAPS_LETTER_SPACING_EM));
    ui.add_space(HEADING_TO_RULE_GAP_PX);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().hline(
        rect.x_range(),
        rect.center().y,
        Stroke::new(1.0, hairline()),
    );
}

fn draw_changelog_item(ui: &mut Ui, item: &ChangelogItem) {
    if !item.bullet {
        draw_item_text(ui, item);
        return;
    }
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let (gutter, _) =
            ui.allocate_exact_size(vec2(BULLET_GUTTER_PX, BODY_FONT_SIZE_PX), Sense::hover());
        paint_square(
            ui.painter(),
            pos2(
                gutter.left() + BULLET_SQUARE_PX / 2.0,
                gutter.top() + BULLET_CENTER_Y_PX,
            ),
            BULLET_SQUARE_PX,
            ink_muted(),
        );
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            draw_item_text(ui, item);
        });
    });
}

fn draw_item_text(ui: &mut Ui, item: &ChangelogItem) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(&item.text).font(body_font()).color(ink()));
        if let Some(link) = &item.link {
            ui.hyperlink_to(DETAILS_LINK_LABEL, link);
        }
    });
}
