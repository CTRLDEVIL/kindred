use kindred_net::MemberStatus;
use kindred_wire::LobbyPayload;

use crate::launcher::{Launcher, Session};
use crate::lobby::{LobbyMeter, LobbyOption, SaveEntry, Seat};
use crate::two_copies::CopyRole;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LobbyTone {
    Good,
    Bad,
    Plain,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LobbyLinkView {
    pub role: CopyRole,
    pub ticket: Option<String>,
    pub status_line: String,
    pub status_tone: LobbyTone,
    pub own_name: String,
    pub partner_name: Option<String>,
    pub partner_line: Option<String>,
    pub partner_ping_ms: Option<u32>,
    pub members: Vec<MemberStatus>,
    pub host_in_game: bool,
    pub game_line: String,
    pub game_tone: LobbyTone,
    pub in_process_pair: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchRequest {
    pub role: CopyRole,
    pub seat: Option<u8>,
    pub save: Option<u32>,
    pub mode: u8,
}

pub trait LobbyGame: Session {
    fn seats() -> &'static [Seat];

    fn max_players() -> usize {
        2
    }

    fn drop_in_out() -> bool {
        false
    }

    fn bundled_portrait(_character_id: &str) -> Option<&'static [u8]> {
        None
    }

    fn saves_heading() -> &'static str {
        "Saves"
    }

    fn lobby_options(_launcher: &Launcher<Self>) -> Vec<LobbyOption> {
        Vec::new()
    }

    fn set_lobby_option(_launcher: &mut Launcher<Self>, _index: usize, _on: bool) {}

    fn lobby_meters(_launcher: &Launcher<Self>) -> Vec<LobbyMeter> {
        Vec::new()
    }

    fn set_lobby_meter(_launcher: &mut Launcher<Self>, _index: usize, _percent: u16) {}

    fn scan_saves(launcher: &Launcher<Self>) -> Vec<SaveEntry>;

    fn save_name(id: u32) -> String {
        format!("Save {id}")
    }

    fn remembered_save(launcher: &Launcher<Self>) -> Option<u32>;

    fn remember_save(_launcher: &mut Launcher<Self>, _save: Option<u32>) {}

    fn seat_allowed(seat: u8, save: Option<&SaveEntry>, role: CopyRole) -> bool;

    fn can_start(launcher: &Launcher<Self>) -> Result<(), String>;

    fn launch(launcher: &mut Launcher<Self>, request: &LaunchRequest) -> Result<(), String>;

    fn started_note(_launcher: &Launcher<Self>, _request: &LaunchRequest) -> String {
        "Starting…".to_owned()
    }

    fn prepare_guest_save(
        _launcher: &mut Launcher<Self>,
        _request: &LaunchRequest,
    ) -> Result<(), String> {
        Ok(())
    }

    fn link_view(launcher: &Launcher<Self>) -> Option<LobbyLinkView>;

    fn send_lobby(launcher: &mut Launcher<Self>, payload: LobbyPayload);

    fn take_lobby_inbox(launcher: &mut Launcher<Self>) -> Vec<LobbyPayload>;

    fn leave_lobby(launcher: &mut Launcher<Self>);
}
