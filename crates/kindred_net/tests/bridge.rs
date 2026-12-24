use std::thread;
use std::time::{Duration, Instant};

use kindred_net::{
    BackgroundBridge, Bridge, BridgeConfig, BridgeGame, Channel, ConnectionState, Invite,
    LINK_LAUNCHER_PEER, LocalLinkTransport, LoopbackNetwork, Role, Session, SessionConfig,
    SessionEvent, Transport, TransportEvent, loopback_factory,
};
use kindred_wire::{
    BuildGate, EnvPrefixes, Envelope, GameMessage, GamePresence, GameReadiness, Hello,
    InvitePrefixes, LinkPayload, LobbyCharacter, LobbyMessage, LobbyPayload, LobbyReady, LobbySave,
    LobbyStart, Member, MemberPing, Ping, Pong, Reject, RejectReason, SessionRules, Target,
    Welcome, WireError, decode_enveloped, encode_enveloped,
};
use serde::{Deserialize, Serialize};

const BUILD: BuildGate = BuildGate {
    time_date_stamp: 7,
    size_of_image: 9,
};
const OTHER_BUILD: BuildGate = BuildGate {
    time_date_stamp: 8,
    size_of_image: 9,
};
const TWO_PLAYERS: u8 = 2;
const SIXTEEN_PLAYERS: u8 = 16;
const WAIT_LIMIT: Duration = Duration::from_secs(10);
const SETTLE_STEPS: usize = 40;
const CLOCK_STEP: Duration = Duration::from_millis(50);
const HOST_GIVE_UP_AFTER: Duration = Duration::from_secs(31);
const HOST_STILL_WAITING_AFTER: Duration = Duration::from_secs(29);
const RULES: SessionRules = SessionRules {
    mode: 0,
    max_players: TWO_PLAYERS,
    map: 0,
};
const MULTI_RULES: SessionRules = SessionRules {
    mode: 0,
    max_players: SIXTEEN_PLAYERS,
    map: 0,
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
enum Msg<const VERSION: u16> {
    Hello(Hello),
    Welcome(Welcome),
    Reject(Reject),
    Ping(Ping),
    Pong(Pong),
    Bye,
    Member(Member),
    MemberLeft { slot: u8 },
    Rules(SessionRules),
    MemberPings(Vec<MemberPing>),
    GamePresence(GamePresence),
    Position { tick: u32, x: i32 },
    Step { tick: u32 },
    Chat(String),
    Note(String),
    Load(u32),
    Ready(LobbyReady),
    Start(LobbyStart),
    Character(LobbyCharacter),
    Save(LobbySave),
    Readiness(GameReadiness),
}

type Current = Msg<4>;
type Older = Msg<3>;

impl<const VERSION: u16> GameMessage for Msg<VERSION> {
    const PROTOCOL_VERSION: u16 = VERSION;
    const MAX_PLAYERS: u8 = SIXTEEN_PLAYERS;
    const ALPN: &'static [u8] = b"bridge-test/1";
    const ENV_PREFIXES: EnvPrefixes = EnvPrefixes {
        current: "TEST_",
        legacy: "OLD_TEST_",
    };
    const INVITE_PREFIXES: InvitePrefixes = InvitePrefixes {
        key: "test2",
        address: "test1",
    };

    fn from_link(payload: LinkPayload) -> Self {
        match payload {
            LinkPayload::Hello(hello) => Msg::Hello(hello),
            LinkPayload::Welcome(welcome) => Msg::Welcome(welcome),
            LinkPayload::Reject(reject) => Msg::Reject(reject),
            LinkPayload::Ping(ping) => Msg::Ping(ping),
            LinkPayload::Pong(pong) => Msg::Pong(pong),
            LinkPayload::Bye => Msg::Bye,
            LinkPayload::Member(member) => Msg::Member(member),
            LinkPayload::MemberLeft { slot } => Msg::MemberLeft { slot },
            LinkPayload::Rules(rules) => Msg::Rules(rules),
            LinkPayload::MemberPings(pings) => Msg::MemberPings(pings),
            LinkPayload::GamePresence(presence) => Msg::GamePresence(presence),
        }
    }

    fn into_link(self) -> Result<LinkPayload, Self> {
        match self {
            Msg::Hello(hello) => Ok(LinkPayload::Hello(hello)),
            Msg::Welcome(welcome) => Ok(LinkPayload::Welcome(welcome)),
            Msg::Reject(reject) => Ok(LinkPayload::Reject(reject)),
            Msg::Ping(ping) => Ok(LinkPayload::Ping(ping)),
            Msg::Pong(pong) => Ok(LinkPayload::Pong(pong)),
            Msg::Bye => Ok(LinkPayload::Bye),
            Msg::Member(member) => Ok(LinkPayload::Member(member)),
            Msg::MemberLeft { slot } => Ok(LinkPayload::MemberLeft { slot }),
            Msg::Rules(rules) => Ok(LinkPayload::Rules(rules)),
            Msg::MemberPings(pings) => Ok(LinkPayload::MemberPings(pings)),
            Msg::GamePresence(presence) => Ok(LinkPayload::GamePresence(presence)),
            other => Err(other),
        }
    }

    fn is_relayed(&self) -> bool {
        matches!(
            self,
            Msg::Chat(_)
                | Msg::Note(_)
                | Msg::Load(_)
                | Msg::Ready(_)
                | Msg::Start(_)
                | Msg::Character(_)
                | Msg::Save(_)
                | Msg::Readiness(_)
        )
    }

    fn is_latest_wins(&self) -> bool {
        matches!(self, Msg::Position { .. })
    }

    fn ordered_tick(&self) -> Option<u32> {
        match self {
            Msg::Position { tick, .. } | Msg::Step { tick } => Some(*tick),
            _ => None,
        }
    }

    fn forwarded_to_other_guests(&self) -> bool {
        matches!(
            self,
            Msg::Chat(_) | Msg::Note(_) | Msg::Load(_) | Msg::Position { .. }
        )
    }

    fn validate(&self) -> Result<(), WireError> {
        Ok(())
    }
}

impl<const VERSION: u16> LobbyMessage for Msg<VERSION> {
    fn from_lobby(payload: LobbyPayload) -> Self {
        match payload {
            LobbyPayload::Ready(ready) => Msg::Ready(ready),
            LobbyPayload::Start(start) => Msg::Start(start),
            LobbyPayload::Character(character) => Msg::Character(character),
            LobbyPayload::Save(save) => Msg::Save(save),
            LobbyPayload::GameReadiness(readiness) => Msg::Readiness(readiness),
        }
    }

    fn into_lobby(self) -> Result<LobbyPayload, Self> {
        match self {
            Msg::Ready(ready) => Ok(LobbyPayload::Ready(ready)),
            Msg::Start(start) => Ok(LobbyPayload::Start(start)),
            Msg::Character(character) => Ok(LobbyPayload::Character(character)),
            Msg::Save(save) => Ok(LobbyPayload::Save(save)),
            Msg::Readiness(readiness) => Ok(LobbyPayload::GameReadiness(readiness)),
            other => Err(other),
        }
    }
}

impl<const VERSION: u16> BridgeGame for Msg<VERSION> {
    fn kind_name(&self) -> &'static str {
        match self {
            Msg::Position { .. } => "Position",
            Msg::Step { .. } => "Step",
            Msg::Chat(_) => "Chat",
            Msg::Note(_) => "Note",
            Msg::Load(_) => "Load",
            _ => "Other",
        }
    }

    fn game_readiness(&self) -> Option<GameReadiness> {
        match self {
            Msg::Readiness(readiness) => Some(*readiness),
            _ => None,
        }
    }

    fn from_game_readiness(readiness: GameReadiness) -> Option<Self> {
        Some(Msg::Readiness(readiness))
    }

    fn keep_for_late_game(&self) -> bool {
        matches!(self, Msg::Note(_) | Msg::Load(_))
    }

    fn clears_kept_messages(&self) -> bool {
        matches!(self, Msg::Load(_))
    }
}

struct Clock(Instant);

impl Clock {
    fn step(&mut self) -> Instant {
        self.0 += CLOCK_STEP;
        self.0
    }
}

struct Game {
    link: LocalLinkTransport,
    seen: Vec<(u8, Channel, Msg<4>)>,
    attached: bool,
}

impl Game {
    fn attach(port: u16) -> Self {
        Self::attach_with(port, BUILD)
    }

    fn attach_with(port: u16, build: BuildGate) -> Self {
        let mut link = LocalLinkTransport::game(build);
        link.join(&Invite::new(format!("link-{port}")).expect("invite"))
            .expect("dials");
        Self {
            link,
            seen: Vec::new(),
            attached: false,
        }
    }

    fn poll(&mut self) {
        let mut events = Vec::new();
        self.link.poll(&mut events);
        for event in events {
            match event {
                TransportEvent::PeerConnected(_) => self.attached = true,
                TransportEvent::Message {
                    payload, channel, ..
                } => {
                    let (envelope, message) = decode_enveloped::<Msg<4>>(&payload).expect("frame");
                    self.seen.push((envelope.from, channel, message));
                }
                TransportEvent::PeerDisconnected(..) => {}
            }
        }
    }

    fn send(&mut self, message: &Msg<4>) {
        self.send_enveloped(Target::Everyone, message);
    }

    fn send_to(&mut self, to: u8, message: &Msg<4>) {
        self.send_enveloped(Target::Slot(to), message);
    }

    fn send_enveloped(&mut self, to: Target, message: &Msg<4>) {
        let frame = encode_enveloped(&Envelope { from: 0, to }, message).expect("encodes");
        let channel = if message.is_latest_wins() {
            Channel::UnreliableLatest
        } else {
            Channel::ReliableOrdered
        };
        self.link
            .send(LINK_LAUNCHER_PEER, channel, &frame)
            .expect("sends");
    }

    fn got(&self, message: &Msg<4>) -> usize {
        self.seen.iter().filter(|(_, _, m)| m == message).count()
    }

    fn got_from(&self, from: u8, message: &Msg<4>) -> usize {
        self.seen
            .iter()
            .filter(|(sender, _, m)| *sender == from && m == message)
            .count()
    }
}

fn config(build: BuildGate, name: &str) -> BridgeConfig {
    BridgeConfig {
        build,
        rules: RULES,
        name: name.to_owned(),
    }
}

fn bridge_on<M: BridgeGame>(net: &LoopbackNetwork, build: BuildGate, name: &str) -> Bridge<M> {
    Bridge::open(loopback_factory(net), config(build, name)).expect("opens")
}

fn pair(net: &LoopbackNetwork) -> (Bridge<Current>, Bridge<Current>) {
    (
        bridge_on(net, BUILD, "Host"),
        bridge_on(net, BUILD, "Guest"),
    )
}

fn wait<A: BridgeGame, B: BridgeGame>(
    clock: &mut Clock,
    a: &mut Bridge<A>,
    b: &mut Bridge<B>,
    mut done: impl FnMut(&mut Bridge<A>, &mut Bridge<B>) -> bool,
) -> bool {
    let deadline = Instant::now() + WAIT_LIMIT;
    while Instant::now() < deadline {
        let now = clock.step();
        a.pump(now);
        b.pump(now);
        if done(a, b) {
            return true;
        }
        thread::sleep(Duration::from_millis(2));
    }
    false
}

fn settle<A: BridgeGame, B: BridgeGame>(clock: &mut Clock, a: &mut Bridge<A>, b: &mut Bridge<B>) {
    for _ in 0..SETTLE_STEPS {
        let now = clock.step();
        a.pump(now);
        b.pump(now);
        thread::sleep(Duration::from_millis(2));
    }
}

fn settle_polling(
    clock: &mut Clock,
    a: &mut Bridge<Current>,
    b: &mut Bridge<Current>,
    game: &mut Game,
) {
    for _ in 0..SETTLE_STEPS {
        let now = clock.step();
        a.pump(now);
        b.pump(now);
        game.poll();
        thread::sleep(Duration::from_millis(2));
    }
}

fn connect(clock: &mut Clock, host: &mut Bridge<Current>, guest: &mut Bridge<Current>) {
    let ticket = host.host().expect("hosts");
    guest.join(&ticket).expect("joins");
    assert!(wait(clock, host, guest, |h, g| {
        h.status().state == ConnectionState::Connected
            && g.status().state == ConnectionState::Connected
    }));
}

fn clock() -> Clock {
    Clock(Instant::now())
}

#[test]
fn host_then_join_connects_both_with_names_and_slots() {
    let net = LoopbackNetwork::new();
    let (mut host, mut guest) = pair(&net);
    let mut clock = clock();
    connect(&mut clock, &mut host, &mut guest);
    assert_eq!(host.status().partner_name.as_deref(), Some("Guest"));
    assert_eq!(guest.status().partner_name.as_deref(), Some("Host"));
    assert_eq!(host.status().own_slot, Some(0));
    assert_eq!(guest.status().own_slot, Some(1));
    assert!(host.status().is_guest() != guest.status().is_guest());
    assert_eq!(host.status().line(), "Connected");
}

#[test]
fn a_bad_ticket_is_refused_before_a_session_starts() {
    let net = LoopbackNetwork::new();
    let mut guest: Bridge<Current> = bridge_on(&net, BUILD, "Guest");
    assert_eq!(guest.join("junk"), Err("Invalid ticket".to_owned()));
    assert_eq!(guest.join("   "), Err("Invalid ticket".to_owned()));
    assert_eq!(guest.status().state, ConnectionState::Idle);
    assert!(!guest.status().session_open());
}

#[test]
fn a_game_message_each_way_keeps_its_kind() {
    let net = LoopbackNetwork::new();
    let (mut host, mut guest) = pair(&net);
    let mut clock = clock();
    let mut host_game = Game::attach(host.port());
    let mut guest_game = Game::attach(guest.port());
    connect(&mut clock, &mut host, &mut guest);
    assert!(wait(&mut clock, &mut host, &mut guest, |_, _| {
        host_game.poll();
        guest_game.poll();
        host_game.attached && guest_game.attached
    }));
    let step = Msg::Step { tick: 1 };
    let position = Msg::Position { tick: 2, x: 5 };
    let chat = Msg::Chat("hi".to_owned());
    for message in [&step, &position, &chat] {
        host_game.send(message);
    }
    guest_game.send(&Msg::Chat("back".to_owned()));
    assert!(wait(&mut clock, &mut host, &mut guest, |_, _| {
        host_game.poll();
        guest_game.poll();
        guest_game.got(&chat) == 1
            && guest_game.got(&step) == 1
            && guest_game.got(&position) == 1
            && host_game.got(&Msg::Chat("back".to_owned())) == 1
    }));
    let channel_of = |message: &Msg<4>| {
        guest_game
            .seen
            .iter()
            .find(|(_, _, m)| m == message)
            .map(|(from, channel, _)| (*from, *channel))
    };
    assert_eq!(channel_of(&step), Some((0, Channel::ReliableOrdered)));
    assert_eq!(channel_of(&position), Some((0, Channel::UnreliableLatest)));
    assert_eq!(channel_of(&chat), Some((0, Channel::ReliableOrdered)));
}

#[test]
fn a_lobby_payload_goes_each_way_and_readiness_reaches_the_game() {
    let net = LoopbackNetwork::new();
    let (mut host, mut guest) = pair(&net);
    let mut clock = clock();
    let mut host_game = Game::attach(host.port());
    let mut guest_game = Game::attach(guest.port());
    assert!(wait(&mut clock, &mut host, &mut guest, |_, _| {
        host_game.poll();
        guest_game.poll();
        host_game.attached && guest_game.attached
    }));
    host_game.send(&Msg::Readiness(GameReadiness::Loading));
    settle(&mut clock, &mut host, &mut guest);
    connect(&mut clock, &mut host, &mut guest);
    let character = LobbyPayload::Character(LobbyCharacter { index: 1 });
    let save = LobbyPayload::Save(LobbySave { save: Some(3) });
    host.send_lobby(character);
    guest.send_lobby(save);
    let (mut to_guest, mut to_host) = (Vec::new(), Vec::new());
    assert!(wait(&mut clock, &mut host, &mut guest, |h, g| {
        to_host.extend(h.take_lobby_inbox());
        to_guest.extend(g.take_lobby_inbox());
        guest_game.poll();
        host_game.poll();
        !to_host.is_empty() && !to_guest.is_empty()
    }));
    assert_eq!(to_guest, vec![character]);
    assert_eq!(to_host, vec![save]);
    assert!(wait(&mut clock, &mut host, &mut guest, |_, _| {
        guest_game.poll();
        guest_game.got(&Msg::Readiness(GameReadiness::Loading)) == 1
    }));
    assert!(
        guest_game
            .seen
            .iter()
            .all(|(_, _, m)| !matches!(m, Msg::Character(_) | Msg::Save(_)))
    );
}

#[test]
fn a_peer_with_another_build_is_refused() {
    let net = LoopbackNetwork::new();
    let mut host: Bridge<Current> = bridge_on(&net, BUILD, "Host");
    let mut guest: Bridge<Current> = bridge_on(&net, OTHER_BUILD, "Guest");
    let mut clock = clock();
    let mut guest_game = Game::attach_with(guest.port(), OTHER_BUILD);
    let ticket = host.host().expect("hosts");
    guest.join(&ticket).expect("joins");
    assert!(wait(&mut clock, &mut host, &mut guest, |_, g| {
        guest_game.poll();
        g.status().state == ConnectionState::Rejected(RejectReason::BuildMismatch)
            && guest_game.got(&Msg::Reject(Reject {
                reason: RejectReason::BuildMismatch,
            })) > 0
    }));
    assert_eq!(guest.status().line(), "Different game build");
    assert_eq!(host.status().state, ConnectionState::Hosting);
}

#[test]
fn a_peer_with_another_protocol_version_is_refused() {
    let net = LoopbackNetwork::new();
    let mut host: Bridge<Current> = bridge_on(&net, BUILD, "Host");
    let mut guest: Bridge<Older> = bridge_on(&net, BUILD, "Guest");
    let mut clock = clock();
    let ticket = host.host().expect("hosts");
    guest.join(&ticket).expect("joins");
    assert!(wait(&mut clock, &mut host, &mut guest, |_, g| {
        g.status().state == ConnectionState::Rejected(RejectReason::VersionMismatch)
    }));
}

#[test]
fn the_game_link_dropping_and_coming_back_greets_the_game_again() {
    let net = LoopbackNetwork::new();
    let (mut host, mut guest) = pair(&net);
    let mut clock = clock();
    let mut host_game = Game::attach(host.port());
    let mut guest_game = Game::attach(guest.port());
    connect(&mut clock, &mut host, &mut guest);
    assert!(wait(&mut clock, &mut host, &mut guest, |h, g| {
        host_game.poll();
        guest_game.poll();
        h.status().game_linked
            && g.status().game_linked
            && guest_game
                .seen
                .iter()
                .any(|(_, _, m)| matches!(m, Msg::Member(_)))
    }));
    drop(guest_game);
    assert!(wait(&mut clock, &mut host, &mut guest, |_, g| {
        host_game.poll();
        !g.status().game_linked
    }));
    assert!(
        guest
            .take_notes()
            .iter()
            .any(|note| note.starts_with("your game's link closed"))
    );
    let mut returned = Game::attach(guest.port());
    assert!(wait(&mut clock, &mut host, &mut guest, |_, g| {
        host_game.poll();
        returned.poll();
        g.status().game_linked
            && returned
                .seen
                .iter()
                .any(|(_, _, m)| matches!(m, Msg::Welcome(w) if w.slot == 1))
            && returned
                .seen
                .iter()
                .any(|(_, _, m)| matches!(m, Msg::Member(m) if m.slot == 0))
    }));
}

#[test]
fn a_game_that_links_late_gets_the_kept_message_once() {
    let net = LoopbackNetwork::new();
    let (mut host, mut guest) = pair(&net);
    let mut clock = clock();
    let mut host_game = Game::attach(host.port());
    connect(&mut clock, &mut host, &mut guest);
    assert!(wait(&mut clock, &mut host, &mut guest, |_, _| {
        host_game.poll();
        host_game.attached
    }));
    for text in ["first", "latest"] {
        host_game.send(&Msg::Note(text.to_owned()));
    }
    host_game.send(&Msg::Chat("not kept".to_owned()));
    settle(&mut clock, &mut host, &mut guest);
    let mut late = Game::attach(guest.port());
    assert!(wait(&mut clock, &mut host, &mut guest, |_, _| {
        late.poll();
        late.got(&Msg::Note("latest".to_owned())) == 1
    }));
    settle_polling(&mut clock, &mut host, &mut guest, &mut late);
    assert_eq!(late.got(&Msg::Note("latest".to_owned())), 1);
    assert_eq!(late.got(&Msg::Note("first".to_owned())), 0);
    assert_eq!(late.got(&Msg::Chat("not kept".to_owned())), 0);
}

#[test]
fn the_host_leaving_fails_the_guest_and_the_guest_leaving_returns_the_host_to_hosting() {
    let net = LoopbackNetwork::new();
    let (mut host, mut guest) = pair(&net);
    let mut clock = clock();
    let mut host_game = Game::attach(host.port());
    let mut guest_game = Game::attach(guest.port());
    connect(&mut clock, &mut host, &mut guest);
    assert!(wait(&mut clock, &mut host, &mut guest, |_, _| {
        host_game.poll();
        guest_game.poll();
        host_game.attached && guest_game.attached
    }));
    guest.stop();
    assert_eq!(guest.status().state, ConnectionState::Idle);
    assert!(wait(&mut clock, &mut host, &mut guest, |h, _| {
        host_game.poll();
        h.status().state == ConnectionState::Hosting
            && host_game.got(&Msg::MemberLeft { slot: 1 }) == 1
    }));
    guest_game.poll();
    assert!(guest_game.got(&Msg::Bye) == 1);

    let ticket = host.status().ticket.clone().expect("still hosting");
    guest.join(&ticket).expect("joins again");
    assert!(wait(&mut clock, &mut host, &mut guest, |h, g| {
        h.status().state == ConnectionState::Connected
            && g.status().state == ConnectionState::Connected
    }));
    host.stop();
    assert!(wait(&mut clock, &mut host, &mut guest, |_, g| {
        guest_game.poll();
        matches!(&g.status().state, ConnectionState::Failed(text) if text.starts_with("Host left"))
            && guest_game.got(&Msg::Bye) == 2
    }));
}

#[test]
fn a_silent_host_is_given_up_on_after_thirty_seconds() {
    let net = LoopbackNetwork::new();
    let mut silent = net.endpoint();
    let ticket = silent.host().expect("hosts");
    let mut guest: Bridge<Current> = bridge_on(&net, BUILD, "Guest");
    guest.join(ticket.as_str()).expect("joins");
    let start = Instant::now();
    guest.pump(start + HOST_STILL_WAITING_AFTER);
    assert_eq!(guest.status().state, ConnectionState::Joining);
    guest.pump(start + HOST_GIVE_UP_AFTER);
    assert_eq!(
        guest.status().state,
        ConnectionState::Failed("Host unreachable".to_owned())
    );
    assert!(!guest.status().session_open());
}

#[test]
fn stopping_twice_and_hosting_twice_leave_one_session() {
    let net = LoopbackNetwork::new();
    let (mut host, mut guest) = pair(&net);
    let mut clock = clock();
    host.stop();
    host.stop();
    assert_eq!(host.status().state, ConnectionState::Idle);
    let first = host.host().expect("hosts");
    let second = host.host().expect("hosts again");
    assert_ne!(first, second);
    assert_eq!(host.status().ticket.as_deref(), Some(second.as_str()));
    guest.join(&second).expect("joins");
    assert!(wait(&mut clock, &mut host, &mut guest, |h, g| {
        h.status().state == ConnectionState::Connected
            && g.status().state == ConnectionState::Connected
    }));
    host.stop();
    host.stop();
    assert_eq!(host.status().state, ConnectionState::Idle);
    assert_eq!(host.status().ticket, None);
}

#[test]
fn a_game_message_before_a_partner_exists_is_dropped_quietly() {
    let net = LoopbackNetwork::new();
    let mut host: Bridge<Current> = bridge_on(&net, BUILD, "Host");
    let mut game = Game::attach(host.port());
    let mut guest: Bridge<Current> = bridge_on(&net, BUILD, "Guest");
    let mut clock = clock();
    host.host().expect("hosts");
    assert!(wait(&mut clock, &mut host, &mut guest, |_, _| {
        game.poll();
        game.attached
    }));
    for tick in 0..5 {
        game.send(&Msg::Step { tick });
    }
    settle(&mut clock, &mut host, &mut guest);
    assert!(
        host.take_notes()
            .iter()
            .all(|note| !note.contains("refused"))
    );
}

#[test]
fn a_kept_message_that_clears_the_keep_leaves_only_itself_for_a_late_game() {
    let net = LoopbackNetwork::new();
    let (mut host, mut guest) = pair(&net);
    let mut clock = clock();
    let mut host_game = Game::attach(host.port());
    connect(&mut clock, &mut host, &mut guest);
    assert!(wait(&mut clock, &mut host, &mut guest, |_, _| {
        host_game.poll();
        host_game.attached
    }));
    host_game.send(&Msg::Note("old".to_owned()));
    host_game.send(&Msg::Load(7));
    settle(&mut clock, &mut host, &mut guest);
    let mut late = Game::attach(guest.port());
    assert!(wait(&mut clock, &mut host, &mut guest, |_, _| {
        late.poll();
        late.got(&Msg::Load(7)) == 1
    }));
    settle_polling(&mut clock, &mut host, &mut guest, &mut late);
    assert_eq!(late.got(&Msg::Load(7)), 1);
    assert_eq!(late.got(&Msg::Note("old".to_owned())), 0);
}

#[test]
fn a_hosting_bridge_does_not_replay_the_last_partners_messages_to_the_next_partner() {
    let net = LoopbackNetwork::new();
    let (mut host, mut guest) = pair(&net);
    let mut clock = clock();
    let mut guest_game = Game::attach(guest.port());
    connect(&mut clock, &mut host, &mut guest);
    assert!(wait(&mut clock, &mut host, &mut guest, |_, _| {
        guest_game.poll();
        guest_game.attached
    }));
    guest_game.send(&Msg::Note("previous partner".to_owned()));
    settle(&mut clock, &mut host, &mut guest);
    guest.stop();
    assert!(wait(&mut clock, &mut host, &mut guest, |h, _| {
        h.status().state == ConnectionState::Hosting
    }));
    let ticket = host.status().ticket.clone().expect("still hosting");
    guest.join(&ticket).expect("joins again");
    assert!(wait(&mut clock, &mut host, &mut guest, |h, g| {
        h.status().state == ConnectionState::Connected
            && g.status().state == ConnectionState::Connected
    }));
    let mut late = Game::attach(host.port());
    assert!(wait(&mut clock, &mut host, &mut guest, |_, _| {
        late.poll();
        late.attached
    }));
    settle_polling(&mut clock, &mut host, &mut guest, &mut late);
    assert_eq!(late.got(&Msg::Note("previous partner".to_owned())), 0);
}

fn multi_bridge(net: &LoopbackNetwork, name: &str) -> Bridge<Current> {
    Bridge::open(
        loopback_factory(net),
        BridgeConfig {
            build: BUILD,
            rules: MULTI_RULES,
            name: name.to_owned(),
        },
    )
    .expect("opens")
}

fn wait_many(
    clock: &mut Clock,
    bridges: &mut [Bridge<Current>],
    mut done: impl FnMut(&mut [Bridge<Current>]) -> bool,
) -> bool {
    let deadline = Instant::now() + WAIT_LIMIT;
    while Instant::now() < deadline {
        let now = clock.step();
        for bridge in bridges.iter_mut() {
            bridge.pump(now);
        }
        if done(bridges) {
            return true;
        }
        thread::sleep(Duration::from_millis(2));
    }
    false
}

fn settle_many(clock: &mut Clock, bridges: &mut [Bridge<Current>], games: &mut [Game]) {
    for _ in 0..SETTLE_STEPS {
        let now = clock.step();
        for bridge in bridges.iter_mut() {
            bridge.pump(now);
        }
        for game in games.iter_mut() {
            game.poll();
        }
        thread::sleep(Duration::from_millis(2));
    }
}

fn connect_multi(
    clock: &mut Clock,
    net: &LoopbackNetwork,
    guest_count: usize,
) -> Vec<Bridge<Current>> {
    let mut bridges = Vec::with_capacity(guest_count + 1);
    let mut host = multi_bridge(net, "Host");
    let ticket = host.host().expect("hosts");
    bridges.push(host);
    for index in 1..=guest_count {
        let mut guest = multi_bridge(net, &format!("Guest{index}"));
        guest.join(&ticket).expect("joins");
        bridges.push(guest);
        let expected_others = index;
        assert!(wait_many(clock, &mut bridges, |all| {
            all.iter().all(|bridge| {
                bridge.status().state == ConnectionState::Connected
                    && bridge.status().members.len() == expected_others
            })
        }));
    }
    bridges
}

#[test]
fn host_and_four_guests_join_without_overwriting_and_sixteen_slots_fill_to_capacity() {
    let net = LoopbackNetwork::new();
    let mut clock = clock();
    let bridges = connect_multi(&mut clock, &net, 4);
    let host_members: Vec<(u8, &str)> = bridges[0]
        .status()
        .members
        .iter()
        .map(|member| (member.slot, member.name.as_str()))
        .collect();
    assert_eq!(
        host_members,
        vec![(1, "Guest1"), (2, "Guest2"), (3, "Guest3"), (4, "Guest4")]
    );
    assert_eq!(bridges[0].status().partner_name.as_deref(), Some("Guest1"));
    for (index, guest) in bridges.iter().enumerate().skip(1) {
        assert_eq!(guest.status().own_slot, Some(index as u8));
        assert_eq!(guest.status().partner_name.as_deref(), Some("Host"));
        assert_eq!(guest.status().members.len(), 4);
        assert_eq!(guest.status().members[0].slot, 0);
        assert_eq!(guest.status().members[0].name, "Host");
    }

    let full_net = LoopbackNetwork::new();
    let mut full = connect_multi(&mut clock, &full_net, 15);
    assert_eq!(full[0].status().members.len(), 15);
    let slots: Vec<u8> = full[0].status().members.iter().map(|m| m.slot).collect();
    assert_eq!(slots, (1..=15).collect::<Vec<u8>>());

    let ticket = full[0].status().ticket.clone().expect("ticket");
    let mut overflow = multi_bridge(&full_net, "Overflow");
    overflow.join(&ticket).expect("joins");
    full.push(overflow);
    assert!(wait_many(&mut clock, &mut full, |all| {
        all.last().expect("overflow").status().state
            == ConnectionState::Rejected(RejectReason::SessionFull)
    }));
}

#[test]
fn broadcast_and_addressed_game_messages_route_through_bridge() {
    let net = LoopbackNetwork::new();
    let mut clock = clock();
    let mut bridges = connect_multi(&mut clock, &net, 3);
    let mut games: Vec<Game> = bridges
        .iter()
        .map(|bridge| Game::attach(bridge.port()))
        .collect();
    assert!(wait_many(&mut clock, &mut bridges, |_| {
        for game in &mut games {
            game.poll();
        }
        games.iter().all(|game| game.attached)
    }));

    let all_chat = Msg::Chat("everyone".to_owned());
    let only_two_chat = Msg::Chat("just two".to_owned());
    let only_two_step = Msg::Step { tick: 7 };
    let guest_to_three = Msg::Chat("from one to three".to_owned());
    let guest_broadcast = Msg::Chat("from one to all".to_owned());

    games[0].send(&all_chat);
    games[0].send_to(2, &only_two_chat);
    games[0].send_to(2, &only_two_step);
    games[1].send_to(3, &guest_to_three);
    games[1].send(&guest_broadcast);

    assert!(wait_many(&mut clock, &mut bridges, |_| {
        for game in &mut games {
            game.poll();
        }
        games[1].got_from(0, &all_chat) == 1
            && games[2].got_from(0, &all_chat) == 1
            && games[3].got_from(0, &all_chat) == 1
            && games[2].got_from(0, &only_two_chat) == 1
            && games[2].got_from(0, &only_two_step) == 1
            && games[3].got_from(1, &guest_to_three) == 1
            && games[0].got_from(1, &guest_broadcast) == 1
            && games[2].got_from(1, &guest_broadcast) == 1
            && games[3].got_from(1, &guest_broadcast) == 1
    }));
    settle_many(&mut clock, &mut bridges, &mut games);

    assert_eq!(games[1].got(&only_two_chat), 0);
    assert_eq!(games[3].got(&only_two_chat), 0);
    assert_eq!(games[1].got(&only_two_step), 0);
    assert_eq!(games[3].got(&only_two_step), 0);
    assert_eq!(games[0].got(&guest_to_three), 0);
    assert_eq!(games[2].got(&guest_to_three), 0);
}

#[test]
fn late_joining_game_receives_all_members_and_per_sender_kept_messages() {
    let net = LoopbackNetwork::new();
    let mut clock = clock();
    let mut bridges = connect_multi(&mut clock, &net, 3);
    let mut senders: Vec<Game> = bridges[0..3]
        .iter()
        .map(|bridge| Game::attach(bridge.port()))
        .collect();
    assert!(wait_many(&mut clock, &mut bridges, |_| {
        for game in &mut senders {
            game.poll();
        }
        senders.iter().all(|game| game.attached)
    }));

    senders[0].send(&Msg::Note("host note".to_owned()));
    senders[1].send(&Msg::Note("old guest1 note".to_owned()));
    senders[1].send(&Msg::Load(42));
    senders[2].send(&Msg::Note("guest2 note".to_owned()));
    settle_many(&mut clock, &mut bridges, &mut senders);

    let mut late = Game::attach(bridges[3].port());
    assert!(wait_many(&mut clock, &mut bridges, |_| {
        late.poll();
        late.got_from(0, &Msg::Note("host note".to_owned())) == 1
            && late.got_from(1, &Msg::Load(42)) == 1
            && late.got_from(2, &Msg::Note("guest2 note".to_owned())) == 1
    }));
    let mut late_slice = [late];
    settle_many(&mut clock, &mut bridges, &mut late_slice);
    let late = &late_slice[0];

    let announced_members: Vec<(u8, String)> = late
        .seen
        .iter()
        .filter_map(|(_, _, message)| match message {
            Msg::Member(member) => Some((member.slot, member.name.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(
        announced_members,
        vec![
            (0, "Host".to_owned()),
            (1, "Guest1".to_owned()),
            (2, "Guest2".to_owned()),
        ]
    );
    assert!(late.seen.iter().any(|(_, _, message)| {
        matches!(message, Msg::Welcome(w) if w.slot == 3 && w.host_name == "Host")
    }));
    assert_eq!(late.got(&Msg::Note("old guest1 note".to_owned())), 0);
}

#[test]
fn guest_leaving_keeps_other_peers_alive_and_host_leaving_tears_down_guests() {
    let net = LoopbackNetwork::new();
    let mut clock = clock();
    let mut bridges = connect_multi(&mut clock, &net, 3);
    let mut games: Vec<Game> = bridges
        .iter()
        .map(|bridge| Game::attach(bridge.port()))
        .collect();
    assert!(wait_many(&mut clock, &mut bridges, |_| {
        for game in &mut games {
            game.poll();
        }
        games.iter().all(|game| game.attached)
    }));

    bridges[2].stop();
    assert!(wait_many(&mut clock, &mut bridges, |all| {
        for game in &mut games {
            game.poll();
        }
        all[0].status().members.len() == 2
            && all[1].status().members.len() == 2
            && all[3].status().members.len() == 2
            && games[0].got(&Msg::MemberLeft { slot: 2 }) == 1
            && games[1].got(&Msg::MemberLeft { slot: 2 }) == 1
            && games[3].got(&Msg::MemberLeft { slot: 2 }) == 1
    }));
    assert_eq!(bridges[0].status().state, ConnectionState::Connected);
    assert_eq!(bridges[1].status().state, ConnectionState::Connected);
    assert_eq!(bridges[3].status().state, ConnectionState::Connected);
    assert_eq!(
        bridges[0]
            .status()
            .members
            .iter()
            .map(|m| m.slot)
            .collect::<Vec<_>>(),
        vec![1, 3]
    );
    assert_eq!(
        bridges[1]
            .status()
            .members
            .iter()
            .map(|m| m.slot)
            .collect::<Vec<_>>(),
        vec![0, 3]
    );

    let still_alive = Msg::Chat("still here".to_owned());
    games[1].send_to(3, &still_alive);
    assert!(wait_many(&mut clock, &mut bridges, |_| {
        for game in &mut games {
            game.poll();
        }
        games[3].got_from(1, &still_alive) == 1
    }));

    bridges[0].stop();
    assert!(wait_many(&mut clock, &mut bridges, |all| {
        for game in &mut games {
            game.poll();
        }
        matches!(&all[1].status().state, ConnectionState::Failed(text) if text.starts_with("Host left"))
            && matches!(&all[3].status().state, ConnectionState::Failed(text) if text.starts_with("Host left"))
            && games[1].got(&Msg::Bye) == 1
            && games[3].got(&Msg::Bye) == 1
    }));
    assert!(bridges[1].status().members.is_empty());
    assert!(bridges[3].status().members.is_empty());
}

#[test]
fn drop_in_out_host_solo_guest_joins_attaches_detaches_and_reattaches() {
    let net = LoopbackNetwork::new();
    let (mut host, mut guest) = pair(&net);
    let mut clock = clock();

    let ticket = host.host().expect("hosts");
    let mut host_game = Game::attach(host.port());
    assert!(wait(&mut clock, &mut host, &mut guest, |h, _| {
        host_game.poll();
        h.status().game_linked
            && h.status().host_in_game
            && host_game
                .seen
                .iter()
                .any(|(_, _, m)| matches!(m, Msg::Welcome(w) if w.slot == 0))
    }));
    assert!(
        host_game
            .seen
            .iter()
            .all(|(_, _, m)| !matches!(m, Msg::Member(_)))
    );

    guest.join(&ticket).expect("joins");
    assert!(wait(&mut clock, &mut host, &mut guest, |h, g| {
        host_game.poll();
        h.status().state == ConnectionState::Connected
            && g.status().state == ConnectionState::Connected
            && g.status().host_in_game
    }));
    settle_polling(&mut clock, &mut host, &mut guest, &mut host_game);
    assert!(!guest.status().game_linked);
    assert!(guest.status().host_in_game);
    assert!(guest.status().members[0].in_game);
    assert!(!host.status().members[0].in_game);
    assert!(
        host_game
            .seen
            .iter()
            .all(|(_, _, m)| !matches!(m, Msg::Member(_)))
    );

    let host_state = Msg::Note("host world state".to_owned());
    host_game.send(&host_state);
    settle_polling(&mut clock, &mut host, &mut guest, &mut host_game);

    let mut guest_game_1 = Game::attach(guest.port());
    let guest_member = Msg::Member(Member {
        slot: 1,
        name: "Guest".to_owned(),
    });
    let host_member = Msg::Member(Member {
        slot: 0,
        name: "Host".to_owned(),
    });
    assert!(wait(&mut clock, &mut host, &mut guest, |h, g| {
        host_game.poll();
        guest_game_1.poll();
        h.status().members[0].in_game
            && g.status().game_linked
            && host_game.got(&guest_member) == 1
            && guest_game_1
                .seen
                .iter()
                .any(|(_, _, m)| matches!(m, Msg::Welcome(w) if w.slot == 1))
            && guest_game_1.got(&host_member) == 1
            && guest_game_1.got_from(0, &host_state) == 1
    }));

    let high_tick = Msg::Position { tick: 100, x: 10 };
    guest_game_1.send(&high_tick);
    assert!(wait(&mut clock, &mut host, &mut guest, |_, _| {
        host_game.poll();
        guest_game_1.poll();
        host_game.got_from(1, &high_tick) == 1
    }));

    drop(guest_game_1);
    assert!(wait(&mut clock, &mut host, &mut guest, |h, g| {
        host_game.poll();
        !g.status().game_linked
            && !h.status().members[0].in_game
            && host_game.got(&Msg::MemberLeft { slot: 1 }) == 1
    }));
    assert_eq!(host.status().state, ConnectionState::Connected);
    assert_eq!(guest.status().state, ConnectionState::Connected);
    assert!(host.status().game_linked);
    assert!(guest.status().host_in_game);
    assert_eq!(host.status().members.len(), 1);
    assert_eq!(host_game.got(&Msg::Bye), 0);

    let mut guest_game_2 = Game::attach(guest.port());
    assert!(wait(&mut clock, &mut host, &mut guest, |h, g| {
        host_game.poll();
        guest_game_2.poll();
        h.status().members[0].in_game
            && g.status().game_linked
            && host_game.got(&guest_member) == 2
            && guest_game_2
                .seen
                .iter()
                .any(|(_, _, m)| matches!(m, Msg::Welcome(w) if w.slot == 1))
            && guest_game_2.got(&host_member) == 1
            && guest_game_2.got_from(0, &host_state) == 1
    }));

    let restarted_tick = Msg::Position { tick: 1, x: 42 };
    let rejoined_chat = Msg::Chat("back in game".to_owned());
    let host_reply = Msg::Chat("welcome back".to_owned());
    guest_game_2.send(&restarted_tick);
    guest_game_2.send(&rejoined_chat);
    host_game.send(&host_reply);
    assert!(wait(&mut clock, &mut host, &mut guest, |_, _| {
        host_game.poll();
        guest_game_2.poll();
        host_game.got_from(1, &restarted_tick) == 1
            && host_game.got_from(1, &rejoined_chat) == 1
            && guest_game_2.got_from(0, &host_reply) == 1
    }));
}

#[test]
fn drop_in_out_multi_guest_presence_fans_out_to_all_peers() {
    let net = LoopbackNetwork::new();
    let mut clock = clock();
    let mut bridges = connect_multi(&mut clock, &net, 2);
    let mut host_game = Game::attach(bridges[0].port());
    let mut guest1_game = Game::attach(bridges[1].port());
    let mut guest2_game = Game::attach(bridges[2].port());
    let guest1_member = Msg::Member(Member {
        slot: 1,
        name: "Guest1".to_owned(),
    });
    assert!(wait_many(&mut clock, &mut bridges, |all| {
        host_game.poll();
        guest1_game.poll();
        guest2_game.poll();
        all.iter()
            .all(|bridge| bridge.status().members.iter().all(|m| m.in_game))
            && host_game.got(&guest1_member) == 1
            && guest2_game.got(&guest1_member) == 1
    }));

    drop(guest1_game);
    assert!(wait_many(&mut clock, &mut bridges, |all| {
        host_game.poll();
        guest2_game.poll();
        !all[1].status().game_linked
            && all[0]
                .status()
                .members
                .iter()
                .any(|m| m.slot == 1 && !m.in_game)
            && all[2]
                .status()
                .members
                .iter()
                .any(|m| m.slot == 1 && !m.in_game)
            && host_game.got(&Msg::MemberLeft { slot: 1 }) == 1
            && guest2_game.got(&Msg::MemberLeft { slot: 1 }) == 1
    }));
    assert_eq!(bridges[0].status().members.len(), 2);
    assert_eq!(bridges[2].status().members.len(), 2);

    let still_playing = Msg::Chat("host and guest2 keep playing".to_owned());
    host_game.send(&still_playing);
    assert!(wait_many(&mut clock, &mut bridges, |_| {
        host_game.poll();
        guest2_game.poll();
        guest2_game.got_from(0, &still_playing) == 1
    }));

    let mut guest1_rejoined = Game::attach(bridges[1].port());
    assert!(wait_many(&mut clock, &mut bridges, |all| {
        host_game.poll();
        guest1_rejoined.poll();
        guest2_game.poll();
        all[1].status().game_linked
            && all[0]
                .status()
                .members
                .iter()
                .all(|member| member.in_game)
            && all[2]
                .status()
                .members
                .iter()
                .all(|member| member.in_game)
            && host_game.got(&guest1_member) == 2
            && guest2_game.got(&guest1_member) == 2
            && guest1_rejoined.got(&Msg::Member(Member {
                slot: 0,
                name: "Host".to_owned(),
            })) == 1
            && guest1_rejoined.got(&Msg::Member(Member {
                slot: 2,
                name: "Guest2".to_owned(),
            })) == 1
    }));
}

#[test]
fn headless_session_peer_sending_gameplay_implicitly_marks_in_game() {
    let net = LoopbackNetwork::new();
    let mut clock = clock();
    let mut host: Bridge<Current> = bridge_on(&net, BUILD, "Host");
    let ticket = host.host().expect("hosts");
    let mut host_game = Game::attach(host.port());

    let mut raw_guest: Session<_, Current> = Session::new(
        net.endpoint(),
        SessionConfig {
            role: Role::Guest,
            name: "Headless".to_owned(),
            build: BUILD,
            rules: RULES,
        },
    );
    raw_guest
        .join(&Invite::new(ticket).expect("invite"))
        .expect("joins");

    let deadline = Instant::now() + WAIT_LIMIT;
    let mut joined = false;
    while Instant::now() < deadline {
        let now = clock.step();
        host.pump(now);
        host_game.poll();
        let mut events = Vec::new();
        raw_guest.poll(now, &mut events);
        if events
            .iter()
            .any(|event| matches!(event, SessionEvent::PlayerJoined { slot: 0, .. }))
        {
            joined = true;
        }
        if joined && host.status().game_linked && host.status().members.len() == 1 {
            break;
        }
        thread::sleep(Duration::from_millis(2));
    }
    assert!(joined);
    assert!(!host.status().members[0].in_game);

    let msg = Msg::Chat("direct session traffic".to_owned());
    raw_guest.send_relayed(&msg).expect("sends");

    let deadline = Instant::now() + WAIT_LIMIT;
    while Instant::now() < deadline {
        let now = clock.step();
        host.pump(now);
        host_game.poll();
        let mut events = Vec::new();
        raw_guest.poll(now, &mut events);
        if host_game.got_from(1, &msg) == 1 {
            break;
        }
        thread::sleep(Duration::from_millis(2));
    }
    assert!(host.status().members[0].in_game);
    let member_pos = host_game
        .seen
        .iter()
        .position(|(_, _, m)| {
            *m == Msg::Member(Member {
                slot: 1,
                name: "Headless".to_owned(),
            })
        })
        .expect("member announced");
    let msg_pos = host_game
        .seen
        .iter()
        .position(|(from, _, m)| *from == 1 && *m == msg)
        .expect("message relayed");
    assert!(member_pos < msg_pos);
}

fn wait_until(limit: Duration, mut done: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + limit;
    while Instant::now() < deadline {
        if done() {
            return true;
        }
        thread::sleep(Duration::from_millis(1));
    }
    false
}

#[test]
fn background_bridge_forwards_bidirectionally_while_caller_sleeps() {
    let net = LoopbackNetwork::new();
    let mut host: BackgroundBridge<Current> =
        BackgroundBridge::open(loopback_factory(&net), config(BUILD, "Host")).expect("opens");
    let mut guest: BackgroundBridge<Current> =
        BackgroundBridge::open(loopback_factory(&net), config(BUILD, "Guest")).expect("opens");

    let ticket = host.host().expect("hosts");
    guest.join(&ticket).expect("joins");

    let mut host_game = Game::attach(host.port());
    let mut guest_game = Game::attach(guest.port());

    assert!(wait_until(WAIT_LIMIT, || {
        host_game.poll();
        guest_game.poll();
        host.status().state == ConnectionState::Connected
            && guest.status().state == ConnectionState::Connected
            && host.status().game_linked
            && guest.status().game_linked
            && host_game
                .seen
                .iter()
                .any(|(_, _, m)| matches!(m, Msg::Welcome(_)))
            && guest_game
                .seen
                .iter()
                .any(|(_, _, m)| matches!(m, Msg::Welcome(_)))
    }));

    let traffic = thread::spawn(move || {
        let mut latencies = Vec::with_capacity(20);
        for tick in 1_u32..=10 {
            let outbound = Msg::Position {
                tick,
                x: tick as i32 * 10,
            };
            let sent_at = Instant::now();
            host_game.send(&outbound);
            assert!(
                wait_until(Duration::from_millis(250), || {
                    guest_game.poll();
                    guest_game.got_from(0, &outbound) == 1
                }),
                "host->guest tick {tick} did not arrive"
            );
            latencies.push(sent_at.elapsed());

            let reply = Msg::Chat(format!("reply-{tick}"));
            let reply_sent_at = Instant::now();
            guest_game.send(&reply);
            assert!(
                wait_until(Duration::from_millis(250), || {
                    host_game.poll();
                    host_game.got_from(1, &reply) == 1
                }),
                "guest->host tick {tick} did not arrive"
            );
            latencies.push(reply_sent_at.elapsed());

            thread::sleep(Duration::from_millis(30));
        }
        latencies
    });

    // Simulate an occluded/stalled GUI thread that never touches either bridge handle for 500 ms.
    thread::sleep(Duration::from_millis(500));

    let mut latencies = traffic.join().expect("traffic thread finished");
    latencies.sort();
    let median_latency = latencies[latencies.len() / 2];
    let max_latency = *latencies.last().expect("recorded latency samples");
    assert!(
        median_latency < Duration::from_millis(50),
        "expected < 50ms median forwarding latency while caller slept, got {median_latency:?} (max {max_latency:?})"
    );
    assert!(
        max_latency < Duration::from_millis(200),
        "expected < 200ms max forwarding latency while caller slept, got {max_latency:?} (median {median_latency:?})"
    );
}

#[test]
fn background_bridge_shuts_down_promptly_on_drop() {
    let net = LoopbackNetwork::new();
    let mut host: BackgroundBridge<Current> =
        BackgroundBridge::open(loopback_factory(&net), config(BUILD, "Host")).expect("opens");
    let mut guest: BackgroundBridge<Current> =
        BackgroundBridge::open(loopback_factory(&net), config(BUILD, "Guest")).expect("opens");

    let ticket = host.host().expect("hosts");
    guest.join(&ticket).expect("joins");
    let mut host_game = Game::attach(host.port());

    assert!(wait_until(WAIT_LIMIT, || {
        host_game.poll();
        host.status().state == ConnectionState::Connected
            && guest.status().state == ConnectionState::Connected
            && host.status().game_linked
            && host_game
                .seen
                .iter()
                .any(|(_, _, m)| matches!(m, Msg::Welcome(_)))
    }));

    let drop_started = Instant::now();
    drop(host);
    assert!(
        drop_started.elapsed() < Duration::from_millis(500),
        "host BackgroundBridge drop took {:?}",
        drop_started.elapsed()
    );

    assert!(wait_until(WAIT_LIMIT, || {
        host_game.poll();
        host_game.got(&Msg::Bye) >= 1
    }));

    let guest_drop_started = Instant::now();
    drop(guest);
    assert!(
        guest_drop_started.elapsed() < Duration::from_millis(500),
        "guest BackgroundBridge drop took {:?}",
        guest_drop_started.elapsed()
    );
}

#[test]
fn background_bridge_exposes_status_notes_and_commands_while_pumping() {
    let net = LoopbackNetwork::new();
    let mut host: BackgroundBridge<Current> = bridge_on(&net, BUILD, "Host")
        .into_background()
        .expect("spawns");
    let mut guest: BackgroundBridge<Current> =
        BackgroundBridge::open(loopback_factory(&net), config(BUILD, "Guest")).expect("opens");

    assert_ne!(host.port(), 0);
    assert_eq!(host.status().state, ConnectionState::Idle);

    let ticket = host.host().expect("hosts");
    assert_eq!(host.status().state, ConnectionState::Hosting);
    assert!(host.status().session_open());
    assert_eq!(host.status().ticket.as_deref(), Some(ticket.as_str()));
    assert!(
        host.take_notes()
            .iter()
            .any(|note| note == "Waiting for player")
    );

    guest.set_name("GuestTwo");
    guest.join(&ticket).expect("joins");
    assert_eq!(guest.status().state, ConnectionState::Joining);
    assert!(guest.take_notes().iter().any(|note| note == "Joining"));

    assert!(wait_until(WAIT_LIMIT, || {
        host.status().state == ConnectionState::Connected
            && guest.status().state == ConnectionState::Connected
    }));
    assert_eq!(host.status().partner_name.as_deref(), Some("GuestTwo"));
    assert_eq!(guest.status().partner_name.as_deref(), Some("Host"));
    assert!(
        host.take_notes()
            .iter()
            .any(|note| note.contains("GuestTwo joined"))
    );

    let host_payload = LobbyPayload::Character(LobbyCharacter { index: 2 });
    let guest_payload = LobbyPayload::Save(LobbySave { save: Some(3) });
    host.send_lobby(host_payload);
    guest.send_lobby(guest_payload);

    let mut host_inbox = Vec::new();
    let mut guest_inbox = Vec::new();
    assert!(wait_until(WAIT_LIMIT, || {
        host_inbox.extend(host.take_lobby_inbox());
        guest_inbox.extend(guest.take_lobby_inbox());
        host_inbox.contains(&guest_payload) && guest_inbox.contains(&host_payload)
    }));

    let mut host_game = Game::attach(host.port());
    assert!(wait_until(WAIT_LIMIT, || {
        host_game.poll();
        host.status().game_linked
    }));
    let direct_note = Msg::Note("from-launcher".to_owned());
    host.send_to_game(&direct_note);
    assert!(wait_until(WAIT_LIMIT, || {
        host_game.poll();
        host_game.got(&direct_note) == 1
    }));

    guest.stop();
    assert_eq!(guest.status().state, ConnectionState::Idle);
    assert!(!guest.status().session_open());
    assert!(wait_until(WAIT_LIMIT, || {
        host.status().state == ConnectionState::Hosting && host.status().members.is_empty()
    }));
}

#[test]
fn background_bridge_propagates_join_errors() {
    let net = LoopbackNetwork::new();
    let mut guest: BackgroundBridge<Current> =
        BackgroundBridge::open(loopback_factory(&net), config(BUILD, "Guest")).expect("opens");

    assert_eq!(guest.join("junk"), Err("Invalid ticket".to_owned()));
    assert_eq!(guest.join("   "), Err("Invalid ticket".to_owned()));
    assert_eq!(guest.status().state, ConnectionState::Idle);
    assert!(!guest.status().session_open());
}
