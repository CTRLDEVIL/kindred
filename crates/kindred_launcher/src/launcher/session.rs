use std::hash::Hash;

use eframe::egui::{Context, Rect, Ui};

use kindred_launcher_core::GameProfile;
use kindred_launcher_core::send_logs::{ExtraPath, SendLogsSpec};

use crate::home::GameCard;
use crate::launcher::{Launcher, RestartRequest};
use crate::saved::GameSettings;
use crate::two_copies::{CopyRole, TwoCopiesSpec, TwoCopyPorts};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsSlot {
    LeftEnd,
    RightMiddle,
    RightEnd,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OwnGameState {
    pub running: bool,
    pub linked: bool,
}

pub trait Session: Sized + 'static {
    type Game: GameProfile + 'static;
    type Settings: GameSettings;
    type Forms;
    type PageKey: Hash;

    fn games() -> &'static [&'static Self::Game];

    fn default_game() -> &'static Self::Game;

    fn new_forms(launcher: &mut Launcher<Self>, restart: &RestartRequest) -> Self::Forms;

    fn frame(launcher: &mut Launcher<Self>, forms: &mut Self::Forms, now_seconds: f64);

    fn on_exit(launcher: &mut Launcher<Self>, forms: &mut Self::Forms);

    fn player_name(launcher: &Launcher<Self>) -> String;

    fn own_game_state(launcher: &Launcher<Self>) -> OwnGameState;

    fn apply_settings(launcher: &mut Launcher<Self>);

    fn has_settings_extra(slot: SettingsSlot, launcher: &Launcher<Self>) -> bool;

    fn draw_settings_extra(
        slot: SettingsSlot,
        ui: &mut Ui,
        launcher: &mut Launcher<Self>,
        forms: &mut Self::Forms,
    );

    fn game_switch_allowed(&self) -> bool;

    fn refresh(launcher: &mut Launcher<Self>);

    fn poll_background(launcher: &mut Launcher<Self>);

    fn tick(launcher: &mut Launcher<Self>, now_seconds: f64, ctx: &Context);

    fn before_page(ui: &mut Ui, launcher: &mut Launcher<Self>, forms: &mut Self::Forms) -> bool;

    fn page_key(launcher: &Launcher<Self>, forms: &Self::Forms) -> Self::PageKey;

    fn draw_game_bar(ui: &mut Ui, launcher: &mut Launcher<Self>, forms: &mut Self::Forms);

    fn draw_game_page(ui: &mut Ui, launcher: &mut Launcher<Self>, forms: &mut Self::Forms);

    fn home_switch_locked(launcher: &Launcher<Self>, forms: &Self::Forms) -> bool;

    fn draw_home_row(
        ui: &mut Ui,
        rect: Rect,
        launcher: &mut Launcher<Self>,
        forms: &mut Self::Forms,
        card: &GameCard<Self::Game>,
        switch_locked: bool,
    );

    fn draw_overlays(ui: &mut Ui, launcher: &mut Launcher<Self>, forms: &mut Self::Forms);

    fn launch_after_setup(_launcher: &mut Launcher<Self>) -> Result<(), String> {
        Err("this game has no launch after setup".to_owned())
    }

    fn send_logs_spec() -> Option<SendLogsSpec> {
        None
    }

    fn send_logs_extras(_launcher: &Launcher<Self>) -> Vec<ExtraPath> {
        Vec::new()
    }

    fn two_copies_spec() -> Option<TwoCopiesSpec> {
        None
    }

    fn two_copy_args(_launcher: &Launcher<Self>, _role: CopyRole) -> Vec<String> {
        Vec::new()
    }

    fn open_two_copy_links(_launcher: &mut Launcher<Self>) -> Result<TwoCopyPorts, String> {
        Err("this game cannot start two copies".to_owned())
    }

    fn two_copies_started(_launcher: &mut Launcher<Self>, _forms: &mut Self::Forms) {}

    fn second_launcher_pair() -> bool {
        false
    }

    fn dev_host(
        _launcher: &mut Launcher<Self>,
        _forms: &mut Self::Forms,
    ) -> Result<String, String> {
        Err("this game cannot host a pair of launchers".to_owned())
    }

    fn dev_join(
        _launcher: &mut Launcher<Self>,
        _forms: &mut Self::Forms,
        _ticket: &str,
    ) -> Result<(), String> {
        Err("this game cannot join from the command line".to_owned())
    }
}
