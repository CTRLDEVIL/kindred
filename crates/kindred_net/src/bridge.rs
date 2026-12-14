mod factory;
mod game_side;
mod remote_side;
mod status;

use std::time::{Duration, Instant};

use kindred_wire::{
    BuildGate, GameReadiness, LinkPayload, LobbyMessage, LobbyPayload, RejectReason, SessionRules,
};

#[cfg(feature = "iroh")]
pub use factory::iroh_factory;
pub use factory::{TransportFactory, loopback_factory};
pub use status::{ConnectionState, LinkStatus};

use crate::{
    Invite, LinkProgress, LocalLinkTransport, NetError, ProgressBoard, Role, Session,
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

/// The parts of a game's message type the bridge cannot know: its names for logs, which of its
/// messages carry the game's readiness, and which are worth replaying to a game that links late.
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
struct Partner {
    slot: u8,
    name: String,
}

pub struct Bridge<M: BridgeGame> {
    link: LocalLinkTransport,
    port: u16,
    factory: TransportFactory,
    build: BuildGate,
    rules: SessionRules,
    name: String,
    remote: Option<RemoteSession<M>>,
    status: LinkStatus,
    partner: Option<Partner>,
    notes: Vec<String>,
    own_readiness: Option<M>,
    progress: ProgressBoard,
    progress_logged: usize,
    asked_at: Option<Instant>,
    last_path_info: Option<Instant>,
    last_reject: Option<RejectReason>,
    protocol_skew_said: bool,
    last_refused: Option<String>,
    lobby_inbox: Vec<LobbyPayload>,
    kept_for_late_game: Vec<(&'static str, M)>,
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
            partner: None,
            notes: Vec::new(),
            own_readiness: None,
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
    }

    pub fn send_lobby(&mut self, payload: LobbyPayload) {
        let message = M::from_lobby(payload);
        let kind = message.kind_name();
        let Some(session) = self.remote.as_mut().filter(|_| self.partner.is_some()) else {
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
        let had_partner = self.partner.is_some();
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
        Ok(session)
    }

    fn forget_session(&mut self) {
        self.partner = None;
        self.lobby_inbox.clear();
        self.kept_for_late_game.clear();
        self.last_refused = None;
        self.asked_at = None;
        self.last_reject = None;
        self.last_path_info = None;
        self.status.ticket = None;
        self.status.partner_name = None;
        self.status.own_slot = None;
        self.status.rtt = None;
        self.status.direct_path = None;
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
        let (Some(session), true) = (self.remote.as_ref(), due) else {
            return;
        };
        let Some(peer) = session.ready_peers().first().copied() else {
            return;
        };
        let rtt = session.rtt(peer);
        let direct = session
            .transport()
            .link_stats(peer)
            .map(|stats| stats.direct);
        self.last_path_info = Some(now);
        self.status.rtt = rtt;
        self.status.direct_path = direct;
    }
}
