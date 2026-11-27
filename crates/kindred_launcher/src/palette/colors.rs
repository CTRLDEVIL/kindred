use eframe::egui::Color32;

use crate::theme::theme;

pub fn ground() -> Color32 {
    from_shared(theme().palette.ground)
}

pub fn band() -> Color32 {
    from_shared(theme().palette.band)
}

pub fn ink() -> Color32 {
    from_shared(theme().palette.ink)
}

pub fn ink_muted() -> Color32 {
    from_shared(theme().palette.ink_muted)
}

pub fn ink_unavailable() -> Color32 {
    from_shared(theme().palette.ink_unavailable)
}

pub fn ink_on_sand() -> Color32 {
    from_shared(theme().palette.ink_on_sand)
}

pub fn ink_muted_on_sand() -> Color32 {
    from_shared(theme().palette.ink_muted_on_sand)
}

pub fn sand() -> Color32 {
    from_shared(theme().palette.sand)
}

pub fn hard_shadow() -> Color32 {
    from_shared(theme().palette.hard_shadow)
}

pub fn hairline() -> Color32 {
    from_shared(theme().palette.hairline)
}

pub fn hairline_strong() -> Color32 {
    from_shared(theme().palette.hairline_strong)
}

pub fn grid_line() -> Color32 {
    from_shared(theme().palette.grid_line)
}

pub fn hatch_line() -> Color32 {
    from_shared(theme().palette.hatch_line)
}

pub fn hatch_line_dense() -> Color32 {
    from_shared(theme().palette.hatch_line_dense)
}

pub fn hover_wash() -> Color32 {
    from_shared(theme().palette.hover_wash)
}

pub fn ready() -> Color32 {
    from_shared(theme().palette.ready)
}

pub fn not_ready() -> Color32 {
    from_shared(theme().palette.not_ready)
}

pub fn ready_on_sand() -> Color32 {
    from_shared(theme().palette.ready_on_sand)
}

pub fn not_ready_on_sand() -> Color32 {
    from_shared(theme().palette.not_ready_on_sand)
}

pub fn scan_line() -> Color32 {
    from_shared(theme().palette.scan_line)
}

pub const fn from_shared(rgba: [u8; 4]) -> Color32 {
    Color32::from_rgba_unmultiplied_const(rgba[0], rgba[1], rgba[2], rgba[3])
}
