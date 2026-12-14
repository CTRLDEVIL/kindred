use eframe::egui::{Align2, Color32, FontId, Rect, TextureHandle, Ui, pos2, vec2};
use kindred_launcher_core::banner_art::SeatArt;
use kindred_ui_style::{CardFrame, SeatNameFont, SeatTabStyle};

use crate::lobby::look_paint::{
    accent, display_font, lobby_style, paint_card_body, paint_card_frame, paint_glyph,
    paint_vertical_tone, spaced_galley,
};
use crate::lobby::seat_card::{SeatCard, paint_art_picture};
use crate::lobby::seat_ledger::{draw_seat_ledger, ledger_height};
use crate::palette::{
    band, from_shared, ink, ink_muted_on_sand, ink_on_sand, ink_unavailable, sand,
};
use crate::parts::StepDirection;
use crate::style::light_family;
use crate::theme::theme;

const NAME_BLOCK_HEIGHT_PX: f32 = 97.0;
const NAME_SIZE_PX: f32 = 86.0;
const NAME_LEFT_PX: f32 = 16.0;
const NAME_TOP_PX: f32 = 6.0;
const NAME_RIGHT_GAP_PX: f32 = 8.0;
const NAME_SPACING_EM: f32 = 0.01;
const NAME_MIN_SIZE_PX: f32 = 32.0;
const NAME_GLYPH_SIZE_PX: f32 = 34.0;
const NAME_GLYPH_RIGHT_PX: f32 = 14.0;
const NAME_GLYPH_STROKE_PX: f32 = 1.6;
const TAB_HEIGHT_PX: f32 = 30.0;
const TAB_GLYPH_CELL_PX: f32 = 34.0;
const TAB_GLYPH_SIZE_PX: f32 = 15.0;
const TAB_GLYPH_STROKE_PX: f32 = 1.7;
const TAB_RULE_PX: f32 = 1.5;
const TAB_TEXT_PAD_PX: f32 = 12.0;
const TAB_TEXT_SIZE_PX: f32 = 18.0;
const TAB_TEXT_SPACING_EM: f32 = 0.12;
const TAB_TEXT_GAP_PX: f32 = 10.0;
const YOU_INSET_PX: f32 = 12.0;
const YOU_SIZE_PX: f32 = 20.0;
const YOU_SPACING_EM: f32 = 0.16;
const YOU_PAD_LEFT_PX: f32 = 15.0;
const YOU_PAD_RIGHT_PX: f32 = 12.0;
const YOU_PAD_Y_PX: f32 = 3.0;
const YOU_SHADOW_PX: f32 = 4.0;
const YOU_LABEL: &str = "YOU";
const TONE_TOP_ALPHA: u8 = 90;
const TONE_MIDDLE_ALPHA: u8 = 26;
const TONE_BOTTOM_ALPHA: u8 = 128;
const TONE_MIDDLE_SHARE: f32 = 0.4;
const TONE_RGB: [u8; 3] = [18, 14, 10];
const SLASH_TEXT: &str = "/";

pub fn draw_framed_seat(
    ui: &mut Ui,
    rect: Rect,
    card: &SeatCard,
    art: Option<&TextureHandle>,
    crop: SeatArt,
    frame: &CardFrame,
) -> Option<StepDirection> {
    let painter = ui.painter();
    paint_card_body(painter, rect, frame);
    let inner = rect.shrink(frame.width_px);
    let art_height =
        (inner.height() - NAME_BLOCK_HEIGHT_PX - ledger_height(card.ledger.has_character)).max(0.0);
    let art_rect = Rect::from_min_size(inner.min, vec2(inner.width(), art_height));
    paint_art_picture(painter, art_rect, art, crop, 1.0);
    let tone =
        |alpha: u8| Color32::from_rgba_unmultiplied(TONE_RGB[0], TONE_RGB[1], TONE_RGB[2], alpha);
    paint_vertical_tone(
        painter,
        art_rect,
        &[
            (0.0, tone(TONE_TOP_ALPHA)),
            (TONE_MIDDLE_SHARE, tone(TONE_MIDDLE_ALPHA)),
            (1.0, tone(TONE_BOTTOM_ALPHA)),
        ],
    );
    painter.rect_filled(
        Rect::from_min_max(
            pos2(art_rect.left(), art_rect.bottom() - frame.width_px),
            art_rect.right_bottom(),
        ),
        0.0,
        from_shared(frame.colour),
    );
    if lobby_style().seat_tab == SeatTabStyle::FilledTab {
        paint_seat_tab(ui, art_rect.min, card);
    }
    if card.you {
        paint_you_badge(ui, art_rect);
    }
    let name_rect = Rect::from_min_size(
        pos2(inner.left(), art_rect.bottom()),
        vec2(inner.width(), NAME_BLOCK_HEIGHT_PX),
    );
    let name_size = lobby_style()
        .metrics
        .filter(|metrics| metrics.is_narrow(ui.ctx().content_rect().width()))
        .map_or(NAME_SIZE_PX, |metrics| metrics.narrow.name_size_px);
    paint_name_block(ui, name_rect, card, name_size);
    let ledger_rect =
        Rect::from_min_max(pos2(inner.left(), name_rect.bottom()), inner.right_bottom());
    let stepped = draw_seat_ledger(ui, ledger_rect, &card.ledger);
    paint_card_frame(ui.painter(), rect, frame);
    stepped
}

fn paint_seat_tab(ui: &Ui, min: eframe::egui::Pos2, card: &SeatCard) {
    let painter = ui.painter();
    let font = display_font(TAB_TEXT_SIZE_PX);
    let number = spaced_galley(
        painter,
        &format!("{:02}", card.number),
        font.clone(),
        ink_on_sand(),
        TAB_TEXT_SPACING_EM,
    );
    let slash = spaced_galley(
        painter,
        SLASH_TEXT,
        font.clone(),
        ink_muted_on_sand(),
        TAB_TEXT_SPACING_EM,
    );
    let role = spaced_galley(
        painter,
        &card.role.to_uppercase(),
        font,
        ink_on_sand(),
        TAB_TEXT_SPACING_EM,
    );
    let glyph_cell = if card.glyph.is_some() {
        TAB_GLYPH_CELL_PX
    } else {
        0.0
    };
    let text_width = number.size().x + slash.size().x + role.size().x + 2.0 * TAB_TEXT_GAP_PX;
    let tab = Rect::from_min_size(
        min,
        vec2(
            glyph_cell + 2.0 * TAB_TEXT_PAD_PX + text_width,
            TAB_HEIGHT_PX,
        ),
    );
    painter.rect_filled(tab, 0.0, sand());
    if let Some(strokes) = card.glyph {
        let cell = Rect::from_min_size(tab.min, vec2(glyph_cell, TAB_HEIGHT_PX));
        paint_glyph(
            painter,
            Rect::from_center_size(cell.center(), vec2(TAB_GLYPH_SIZE_PX, TAB_GLYPH_SIZE_PX)),
            strokes,
            ink_on_sand(),
            TAB_GLYPH_STROKE_PX,
        );
        painter.rect_filled(
            Rect::from_min_size(
                pos2(cell.right() - TAB_RULE_PX, cell.top()),
                vec2(TAB_RULE_PX, TAB_HEIGHT_PX),
            ),
            0.0,
            ink_on_sand(),
        );
    }
    let mut left = tab.left() + glyph_cell + TAB_TEXT_PAD_PX;
    let middle = tab.center().y;
    for (galley, colour) in [
        (number, ink_on_sand()),
        (slash, ink_muted_on_sand()),
        (role, ink_on_sand()),
    ] {
        let width = galley.size().x;
        painter.galley(pos2(left, middle - galley.size().y / 2.0), galley, colour);
        left += width + TAB_TEXT_GAP_PX;
    }
}

fn paint_you_badge(ui: &Ui, art: Rect) {
    let painter = ui.painter();
    let galley = spaced_galley(
        painter,
        YOU_LABEL,
        display_font(YOU_SIZE_PX),
        ink(),
        YOU_SPACING_EM,
    );
    let size = vec2(
        galley.size().x + YOU_PAD_LEFT_PX + YOU_PAD_RIGHT_PX,
        galley.size().y + 2.0 * YOU_PAD_Y_PX,
    );
    let badge = Rect::from_min_size(
        pos2(
            art.right() - YOU_INSET_PX - size.x,
            art.top() + YOU_INSET_PX,
        ),
        size,
    );
    painter.rect_filled(
        badge.translate(vec2(YOU_SHADOW_PX, YOU_SHADOW_PX)),
        0.0,
        band(),
    );
    painter.rect_filled(badge, 0.0, accent());
    painter.galley(
        pos2(badge.left() + YOU_PAD_LEFT_PX, badge.top() + YOU_PAD_Y_PX),
        galley,
        ink(),
    );
}

fn paint_name_block(ui: &Ui, rect: Rect, card: &SeatCard, name_size: f32) {
    let painter = ui.painter();
    let colour = if card.name_open {
        ink_unavailable()
    } else {
        ink()
    };
    let font = match lobby_style().seat_name_font {
        SeatNameFont::Display => display_font(name_size),
        SeatNameFont::Light => FontId::new(name_size, light_family()),
    };
    let glyph_room = if card.glyph.is_some() {
        NAME_GLYPH_SIZE_PX + NAME_GLYPH_RIGHT_PX
    } else {
        0.0
    };
    let name = card.name.to_uppercase();
    let room = (rect.width() - NAME_LEFT_PX - glyph_room - NAME_RIGHT_GAP_PX).max(1.0);
    let natural = spaced_galley(painter, &name, font.clone(), colour, NAME_SPACING_EM);
    let galley = if natural.size().x > room {
        let fitted = FontId::new(
            (font.size * room / natural.size().x).max(NAME_MIN_SIZE_PX),
            font.family,
        );
        spaced_galley(painter, &name, fitted, colour, NAME_SPACING_EM)
    } else {
        natural
    };
    let top = rect.top() + NAME_TOP_PX + (name_size - galley.size().y) / 2.0;
    painter
        .with_clip_rect(Rect::from_min_max(
            rect.min,
            pos2(rect.right() - glyph_room, rect.bottom()),
        ))
        .galley(pos2(rect.left() + NAME_LEFT_PX, top), galley, colour);
    if let Some(strokes) = card.glyph {
        let glyph = Align2::RIGHT_CENTER.anchor_size(
            pos2(rect.right() - NAME_GLYPH_RIGHT_PX, rect.center().y),
            vec2(NAME_GLYPH_SIZE_PX, NAME_GLYPH_SIZE_PX),
        );
        paint_glyph(
            painter,
            glyph,
            strokes,
            from_shared(theme().palette.ink_unavailable),
            NAME_GLYPH_STROKE_PX,
        );
    }
}
