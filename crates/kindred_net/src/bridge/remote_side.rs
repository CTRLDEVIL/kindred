use std::time::Instant;

use kindred_wire::{LinkPayload, LobbyPayload, Reject};

use crate::bridge::{Bridge, BridgeGame, ConnectionState, Partner};
use crate::{LeaveReason, SessionEvent};

impl<M: BridgeGame> Bridge<M> {
    pub(super) fn pump_remote(&mut self, now: Instant) {
        let Some(session) = self.remote.as_mut() else {
            return;
        };
        let mut events = Vec::new();
        session.poll(now, &mut events);
        for event in events {
            self.on_remote_event(event);
        }
    }

    fn on_remote_event(&mut self, event: SessionEvent<M>) {
        match event {
            SessionEvent::PlayerJoined { slot, name, .. } => self.on_partner_joined(slot, name),
            SessionEvent::Message { from, message } => {
                if self.is_partner(from) {
                    self.on_partner_message(from, message);
                }
            }
            SessionEvent::MessageWithTrailingBytes {
                from,
                message,
                body,
                ..
            } => {
                if self.is_partner(from) {
                    self.relay_to_game(from, &message, Some(&body));
                }
            }
            SessionEvent::PlayerLeft { slot, reason, .. } => self.on_partner_left(slot, reason),
            SessionEvent::Rejected { reason } => {
                self.remote = None;
                self.forget_session();
                self.last_reject = Some(reason);
                self.status.state = ConnectionState::Rejected(reason);
                self.notes.push(format!("Join refused: {reason:?}"));
                self.send_to_game(&M::from_link(LinkPayload::Reject(Reject { reason })));
            }
            SessionEvent::RulesChanged(rules) => {
                self.send_to_game(&M::from_link(LinkPayload::Rules(rules)));
            }
            SessionEvent::MemberPings(_) => {}
            SessionEvent::PeerRefused { reason, .. } => {
                self.notes.push(format!("Player refused: {reason:?}"));
            }
        }
    }

    fn on_partner_message(&mut self, from: u8, message: M) {
        match message.into_lobby() {
            Ok(LobbyPayload::GameReadiness(readiness)) => {
                if let Some(message) = M::from_game_readiness(readiness) {
                    self.relay_to_game(from, &message, None);
                }
            }
            Ok(payload) => self.lobby_inbox.push(payload),
            Err(message) => {
                self.keep_for_a_late_game(&message);
                self.relay_to_game(from, &message, None);
            }
        }
    }

    fn is_partner(&self, slot: u8) -> bool {
        self.partner
            .as_ref()
            .is_some_and(|partner| partner.slot == slot)
    }

    fn on_partner_joined(&mut self, slot: u8, name: String) {
        self.notes.push(format!("{name} joined (slot {slot})"));
        self.partner = Some(Partner {
            slot,
            name: name.clone(),
        });
        self.status.partner_name = Some(name);
        self.status.state = ConnectionState::Connected;
        self.status.own_slot = self
            .remote
            .as_ref()
            .and_then(|session| session.local_slot());
        self.last_path_info = None;
        self.share_own_readiness();
        self.welcome_game();
    }

    fn on_partner_left(&mut self, slot: u8, reason: LeaveReason) {
        let Some(partner) = self.partner.take().filter(|partner| partner.slot == slot) else {
            return;
        };
        self.lobby_inbox.clear();
        self.kept_for_late_game.clear();
        self.notes
            .push(format!("{} left: {}", partner.name, reason.label()));
        self.status.partner_name = None;
        self.status.rtt = None;
        self.status.direct_path = None;
        let hosting = self
            .remote
            .as_ref()
            .is_some_and(|session| session.local_slot() == Some(0));
        if hosting {
            self.status.state = ConnectionState::Hosting;
            self.send_to_game(&M::from_link(LinkPayload::MemberLeft { slot }));
            return;
        }
        self.remote = None;
        let message = format!("Host left: {}", reason.label());
        self.forget_session();
        self.status.state = ConnectionState::Failed(message);
        self.send_to_game(&M::from_link(LinkPayload::Bye));
    }
}
