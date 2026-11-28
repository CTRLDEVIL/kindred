use std::sync::OnceLock;

use kindred_ui_style::{Palette, Theme};

static MENU_THEME: OnceLock<&'static Theme> = OnceLock::new();

pub fn set_menu_theme(theme: &'static Theme) {
    let _ = MENU_THEME.set(theme);
}

pub fn menu_theme() -> &'static Theme {
    MENU_THEME
        .get()
        .copied()
        .expect("the menu theme is set before anything draws")
}

pub fn menu_palette() -> &'static Palette {
    &menu_theme().palette
}
