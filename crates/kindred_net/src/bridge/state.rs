use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use kindred_wire::{
    BuildGate, GameReadiness, LinkPayload, LobbyMessage, LobbyPayload, RejectReason, SessionRules,
};

use crate::bridge::{
    BackgroundBridge, ConnectionState, LinkStatus, MemberStatus, TransportFactory,
};
use crate::{
    Invite, LinkProgress, LocalLinkTransport, NetError, PeerId, ProgressBoard, Role, Session,
    SessionConfig, Transport,
};

const HOST_ANSWER_TIMEOUT: Duration = Duration::from_secs(30);
const PATH_INFO_INTERVAL: Duration = Duration::from_secs(1);
const INVALID_TICKET_TEXT: &str = "Invalid ticket";
const HOST_UNREACHABLE_TEXT: &str = "Host unreachable";
const HOST_KEY_NOT_FOUND_TEXT: &str = "Host not found";

type RemoteSession<M> = Session<Box<dyn Transport>, M>;

pub struct BridgeConfig {
    pub build: BuildGate,
    pub rules: SessionRules,
    pub name: String,
}

pub trait BridgeGame: LobbyMessage {
    fn kind_name(&self) -> &'static str;

    fn game_readiness(&self) -> Option<GameReadiness> {
        None
    }

    fn from_game_readiness(_readiness: GameReadiness) -> Option<Self> {
        None
    }

    fn keep_for_late_game(&self) -> bool {
        false
    }

    fn clears_kept_messages(&self) -> bool {
        false
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Partner {
    pub(super) slot: u8,
    pub(super) name: String,
    pub(super) peer: PeerId,
    pub(super) rtt: Option<Duration>,
    pub(super) direct_path: Option<bool>,
    pub(super) in_game: bool,
}

pub struct Bridge<M: BridgeGame> {
    pub(super) link: LocalLinkTransport,
    pub(super) port: u16,
    pub(super) factory: TransportFactory,
    pub(super) build: BuildGate,
    pub(super) rules: SessionRules,
    pub(super) name: String,
    pub(super) remote: Option<RemoteSession<M>>,
    pub(super) status: LinkStatus,
    pub(super) partners: BTreeMap<u8, Partner>,
    pub(super) notes: Vec<String>,
    pub(super) own_readiness: Option<M>,
    pub(super) game_welcomed: bool,
    pub(super) progress: ProgressBoard,
    pub(super) progress_logged: usize,
    pub(super) asked_at: Option<Instant>,
    pub(super) last_path_info: Option<Instant>,
    pub(super) last_reject: Option<RejectReason>,
    pub(super) protocol_skew_said: bool,
    pub(super) last_refused: Option<String>,
    pub(super) lobby_inbox: Vec<(u8, LobbyPayload)>,
    pub(super) kept_for_late_game: Vec<(u8, &'static str, M)>,
}

impl<M: BridgeGame> Bridge<M> {
    pub fn open(factory: TransportFactory, config: BridgeConfig) -> Result<Self, String> {
        let mut link = LocalLinkTransport::launcher(Some(config.build));
        link.host().map_err(|error| error.to_string())?;
        let port = link
            .local_port()
            .ok_or_else(|| "No game link port".to_owned())?;
        Ok(Self {
            link,
            port,
            factory,
            build: config.build,
            rules: config.rules,
            name: config.name,
            remote: None,
            status: LinkStatus::default(),
            partners: BTreeMap::new(),
            notes: Vec::new(),
            own_readiness: None,
            game_welcomed: false,
            progress: ProgressBoard::default(),
            progress_logged: 0,
            asked_at: None,
            last_path_info: None,
            last_reject: None,
            protocol_skew_said: false,
            last_refused: None,
            lobby_inbox: Vec::new(),
            kept_for_late_game: Vec::new(),
        })
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn status(&self) -> &LinkStatus {
        &self.status
    }

    pub fn set_name(&mut self, name: &str) {
        self.name = name.to_owned();
        if let Some(session) = self.remote.as_mut() {
            session.set_name(name);
        }
    }

    pub fn take_notes(&mut self) -> Vec<String> {
        std::mem::take(&mut self.notes)
    }

    pub fn take_lobby_inbox(&mut self) -> Vec<LobbyPayload> {
        std::mem::take(&mut self.lobby_inbox)
            .into_iter()
            .map(|(_, payload)| payload)
            .collect()
    }

    pub fn send_lobby(&mut self, payload: LobbyPayload) {
        let message = M::from_lobby(payload);
        let kind = message.kind_name();
        let Some(session) = self.remote.as_mut().filter(|_| !self.partners.is_empty()) else {
            return;
        };
        if let Err(error) = session.send_relayed(&message) {
            self.note_refused(kind, &error);
        }
    }

    pub fn send_to_game(&mut self, message: &M) {
        self.relay_to_game(self.own_slot(), message, None);
    }

    pub fn host(&mut self) -> Result<String, String> {
        self.stop();
        let mut session = self.new_session(Role::Host)?;
        let invite = session.host().map_err(|error| error.to_string())?;
        let ticket = invite.as_str().to_owned();
        self.remote = Some(session);
        self.status.state = ConnectionState::Hosting;
        self.status.ticket = Some(ticket.clone());
        self.status.own_slot = Some(0);
        self.status.host_in_game = self.status.game_linked;
        if self.status.game_linked {
            self.welcome_game();
        }
        self.notes.push("Waiting for player".to_owned());
        Ok(ticket)
    }

    pub fn join(&mut self, ticket: &str) -> Result<(), String> {
        let invite =
            Invite::new(ticket.trim().to_owned()).map_err(|_| INVALID_TICKET_TEXT.to_owned())?;
        self.stop();
        let mut session = self.new_session(Role::Guest)?;
        session
            .join(&invite)
            .map_err(|_: NetError| INVALID_TICKET_TEXT.to_owned())?;
        self.remote = Some(session);
        self.status.state = ConnectionState::Joining;
        self.notes.push("Joining".to_owned());
        Ok(())
    }

    pub fn stop(&mut self) {
        let had_partner = !self.partners.is_empty();
        if let Some(mut session) = self.remote.take() {
            session.close();
        }
        if had_partner {
            self.send_to_game(&M::from_link(LinkPayload::Bye));
        }
        self.forget_session();
        self.status.state = ConnectionState::Idle;
    }

    pub fn pump(&mut self, now: Instant) {
        self.pump_link();
        self.pump_remote(now);
        self.log_progress();
        self.give_up_on_a_silent_host(now);
        self.refresh_path_info(now);
    }

    pub fn into_background(self) -> Result<BackgroundBridge<M>, String>
    where
        M: Send + 'static,
    {
        BackgroundBridge::spawn(self)
    }

    fn new_session(&mut self, role: Role) -> Result<RemoteSession<M>, String> {
        let sink = self.progress.fresh_sink();
        self.progress_logged = 0;
        self.asked_at = Some(Instant::now());
        let transport = (self.factory)().map_err(|error| error.to_string())?;
        let mut session = Session::new(
            transport,
            SessionConfig {
                role,
                name: self.name.clone(),
                build: self.build,
                rules: self.rules,
            },
        );
        session.report_progress(sink);
        session.set_in_game(self.status.game_linked);
        Ok(session)
    }

    pub(super) fn forget_session(&mut self) {
        self.partners.clear();
        self.lobby_inbox.clear();
        self.kept_for_late_game.clear();
        self.game_welcomed = false;
        self.last_refused = None;
        self.asked_at = None;
        self.last_reject = None;
        self.last_path_info = None;
        self.status.ticket = None;
        self.status.partner_name = None;
        self.status.own_slot = None;
        self.status.rtt = None;
        self.status.direct_path = None;
        self.status.members.clear();
        self.status.host_in_game = false;
    }

    pub(super) fn sync_members(&mut self) {
        self.status.members = self
            .partners
            .values()
            .map(|partner| MemberStatus {
                slot: partner.slot,
                name: partner.name.clone(),
                rtt_ms: partner
                    .rtt
                    .map(|rtt| u32::try_from(rtt.as_millis()).unwrap_or(u32::MAX)),
                direct_path: partner.direct_path.unwrap_or(false),
                in_game: partner.in_game,
            })
            .collect();
        let first = self.partners.values().next();
        self.status.partner_name = first.map(|partner| partner.name.clone());
        self.status.rtt = first.and_then(|partner| partner.rtt);
        self.status.direct_path = first.and_then(|partner| partner.direct_path);
        self.status.host_in_game = match self.status.own_slot {
            Some(0) => self.status.game_linked,
            Some(_) => self.partners.get(&0).is_some_and(|partner| partner.in_game),
            None => false,
        };
    }

    fn log_progress(&mut self) {
        let Some(asked_at) = self.asked_at else {
            return;
        };
        let entries = self.progress.entries();
        for entry in entries.iter().skip(self.progress_logged) {
            let after = entry.at.saturating_duration_since(asked_at);
            self.notes.push(format!(
                "link {:.1}s: {}",
                after.as_secs_f32(),
                entry.progress.describe()
            ));
        }
        self.progress_logged = entries.len();
    }

    fn give_up_on_a_silent_host(&mut self, now: Instant) {
        let joining = self.status.state == ConnectionState::Joining;
        let Some(asked_at) = self.asked_at.filter(|_| joining) else {
            return;
        };
        let entries = self.progress.entries();
        let key_not_found = entries
            .iter()
            .any(|entry| matches!(entry.progress, LinkProgress::HostNotFound { .. }));
        let dial_failed = entries
            .iter()
            .any(|entry| entry.progress == LinkProgress::DialFailed);
        let timed_out = now.saturating_duration_since(asked_at) >= HOST_ANSWER_TIMEOUT;
        if !key_not_found && !dial_failed && !timed_out {
            return;
        }
        let message = if key_not_found {
            HOST_KEY_NOT_FOUND_TEXT
        } else {
            HOST_UNREACHABLE_TEXT
        };
        self.stop();
        self.notes.push(message.to_owned());
        self.status.state = ConnectionState::Failed(message.to_owned());
    }

    fn refresh_path_info(&mut self, now: Instant) {
        let due = self
            .last_path_info
            .is_none_or(|at| now.saturating_duration_since(at) >= PATH_INFO_INTERVAL);
        if !due || self.partners.is_empty() {
            return;
        }
        let Some(session) = self.remote.as_ref() else {
            return;
        };
        let hosting = session.local_slot() == Some(0);
        for partner in self.partners.values_mut() {
            if hosting || partner.slot == 0 {
                partner.rtt = session.rtt(partner.peer);
                partner.direct_path = session
                    .transport()
                    .link_stats(partner.peer)
                    .map(|stats| stats.direct);
            }
        }
        self.last_path_info = Some(now);
        self.sync_members();
    }
}
