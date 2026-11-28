use kindred_launcher_core::AppIdentity;
use kindred_ui_style::{KINDRED_THEME, Theme};

use crate::launcher::Session;
use crate::saved::SavedConfig;
use crate::setup::install_app;

pub struct LauncherConfig<S: Session> {
    pub identity: &'static AppIdentity,
    pub theme: Option<&'static Theme>,
    pub window_icon_png: &'static [u8],
    pub dev_build: bool,
    pub new_session: fn(&SavedConfig<S::Settings>) -> S,
}

impl<S: Session> LauncherConfig<S> {
    pub fn install(&self) {
        install_app(
            self.identity,
            self.theme.unwrap_or(&KINDRED_THEME),
            self.dev_build,
        );
    }
}
