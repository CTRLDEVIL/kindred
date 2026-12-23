use std::time::Duration;

use kindred_wire::RejectReason;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectionState {
    Idle,
    Hosting,
    Joining,
    Connected,
    Failed(String),
    Rejected(RejectReason),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemberStatus {
    pub slot: u8,
    pub name: String,
    pub rtt_ms: Option<u32>,
    pub direct_path: bool,
    pub in_game: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LinkStatus {
    pub state: ConnectionState,
    pub ticket: Option<String>,
    pub partner_name: Option<String>,
    pub own_slot: Option<u8>,
    pub rtt: Option<Duration>,
    pub direct_path: Option<bool>,
    pub members: Vec<MemberStatus>,
    pub game_linked: bool,
    pub host_in_game: bool,
}

impl Default for LinkStatus {
    fn default() -> Self {
        Self {
            state: ConnectionState::Idle,
            ticket: None,
            partner_name: None,
            own_slot: None,
            rtt: None,
            direct_path: None,
            members: Vec::new(),
            game_linked: false,
            host_in_game: false,
        }
    }
}

impl LinkStatus {
    pub fn is_guest(&self) -> bool {
        self.own_slot.is_some_and(|slot| slot != 0) || self.state == ConnectionState::Joining
    }

    pub fn session_open(&self) -> bool {
        matches!(
            self.state,
            ConnectionState::Hosting | ConnectionState::Joining | ConnectionState::Connected
        )
    }

    pub fn line(&self) -> String {
        match &self.state {
            ConnectionState::Idle => "No session".to_owned(),
            ConnectionState::Hosting => "Waiting for player".to_owned(),
            ConnectionState::Joining => "Joining".to_owned(),
            ConnectionState::Connected => "Connected".to_owned(),
            ConnectionState::Failed(message) => message.clone(),
            ConnectionState::Rejected(reason) => rejected_text(*reason).to_owned(),
        }
    }
}

fn rejected_text(reason: RejectReason) -> &'static str {
    match reason {
        RejectReason::VersionMismatch => "Different mod release",
        RejectReason::BuildMismatch => "Different game build",
        RejectReason::SessionFull => "Session full",
        RejectReason::Malformed => "Join refused",
        RejectReason::RemovedByHost => "Removed by host",
    }
}
