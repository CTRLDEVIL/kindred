use std::sync::OnceLock;

use kindred_ui_style::{ControlStyle, Theme};

static CURRENT_THEME: OnceLock<&'static Theme> = OnceLock::new();

pub fn set_theme(theme: &'static Theme) {
    let _ = CURRENT_THEME.set(theme);
}

pub fn theme() -> &'static Theme {
    CURRENT_THEME
        .get()
        .copied()
        .expect("the launcher theme is set before anything draws")
}

pub fn controls() -> &'static ControlStyle {
    &theme().control_style
}
