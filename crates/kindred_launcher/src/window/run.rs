use eframe::egui;
use kindred_launcher_core::LauncherScale;
use kindred_launcher_core::self_check::SELF_CHECK_ARGUMENT;

use crate::launcher::{Session, run_self_check};
use crate::saved::{SavedConfig, config_path, migrate_app_folders};
use crate::setup::LauncherConfig;
use crate::style::apply_launcher_look;
use crate::window::app::LauncherApp;
use crate::window::{WINDOW_HEIGHT, WINDOW_MIN_HEIGHT, WINDOW_MIN_WIDTH, WINDOW_WIDTH};

pub fn run<S: Session>(config: LauncherConfig<S>) -> eframe::Result {
    if std::env::args()
        .skip(1)
        .any(|argument| argument == SELF_CHECK_ARGUMENT)
    {
        std::process::exit(run_self_check(&config));
    }
    config.install();
    migrate_app_folders();
    let scale = stored_scale::<S>();
    let identity = config.identity;
    let icon = window_icon(config.window_icon_png);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([
                WINDOW_WIDTH * scale.factor(),
                WINDOW_HEIGHT * scale.factor(),
            ])
            .with_min_inner_size([
                WINDOW_MIN_WIDTH * scale.factor(),
                WINDOW_MIN_HEIGHT * scale.factor(),
            ])
            .with_app_id(identity.app_dir_name)
            .with_icon(icon),
        ..Default::default()
    };
    eframe::run_native(
        identity.display_name,
        options,
        Box::new(move |creation| {
            apply_launcher_look(&creation.egui_ctx);
            creation.egui_ctx.set_zoom_factor(scale.factor());
            creation
                .egui_ctx
                .options_mut(|options| options.zoom_with_keyboard = false);
            Ok(Box::new(LauncherApp::start(&config)))
        }),
    )
}

fn stored_scale<S: Session>() -> LauncherScale {
    config_path()
        .map(|path| SavedConfig::<S::Settings>::load(&path).scale)
        .unwrap_or_default()
}

fn window_icon(png: &[u8]) -> egui::IconData {
    eframe::icon_data::from_png_bytes(png).unwrap_or_default()
}
