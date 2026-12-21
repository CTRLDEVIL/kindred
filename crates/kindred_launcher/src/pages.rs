mod downloads;
mod game_title;
mod home;
mod logs;
mod page_art;
mod settings;
mod settings_advanced;
#[cfg(feature = "dev-channel")]
mod settings_dev_channel;
mod settings_downloads;
mod settings_fields;
mod settings_game;
mod settings_prerequisites;
mod settings_send_logs;
mod settings_updates;
mod settings_window;
mod shell;
mod split_title;
mod top_bar;
mod update_changelog;

pub use game_title::game_title_job;
pub use logs::draw_logs;
pub use settings::draw_settings;
pub use settings_advanced::draw_advanced_panel;
pub use shell::{SIDE_GUTTER_PX, draw};
pub use top_bar::{TOP_BAR_HEIGHT_PX, draw_tab_bar};
pub use update_changelog::draw_update_changelog_panel;
