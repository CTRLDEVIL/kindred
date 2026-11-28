use std::sync::OnceLock;

use kindred_launcher_core::AppIdentity;
use kindred_ui_style::Theme;

use crate::theme::set_theme;

#[derive(Debug, Clone, Copy)]
struct InstalledApp {
    identity: &'static AppIdentity,
    dev_build: bool,
}

static INSTALLED_APP: OnceLock<InstalledApp> = OnceLock::new();

pub fn install_app(identity: &'static AppIdentity, theme: &'static Theme, dev_build: bool) {
    set_theme(theme);
    let _ = INSTALLED_APP.set(InstalledApp {
        identity,
        dev_build,
    });
}

pub fn identity() -> &'static AppIdentity {
    INSTALLED_APP
        .get()
        .expect("the launcher app is installed before anything reads it")
        .identity
}

pub fn dev_build() -> bool {
    INSTALLED_APP.get().is_some_and(|app| app.dev_build)
}

pub fn window_title() -> &'static str {
    identity().display_name
}
