use std::time::{Duration, Instant};

use kindred_wire::{GameReadiness, LinkPayload, LobbyPayload, Member, MemberPing, Reject};

use crate::bridge::{Bridge, BridgeGame, ConnectionState, Partner};
use crate::{LeaveReason, PeerId, SessionEvent};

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
            SessionEvent::PlayerJoined { slot, name, peer } => {
                self.on_partner_joined(slot, name, peer);
            }
            SessionEvent::Message { from, message } => {
                if self.partners.contains_key(&from) {
                    self.on_partner_message(from, message);
                }
            }
            SessionEvent::MessageWithTrailingBytes {
                from,
                message,
                body,
                ..
            } => {
                if self.partners.contains_key(&from) {
                    self.on_partner_game_presence(from, true);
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
            SessionEvent::MemberPings(pings) => self.on_member_pings(&pings),
            SessionEvent::GamePresence { slot, in_game } => {
                self.on_partner_game_presence(slot, in_game);
            }
            SessionEvent::PeerRefused { reason, .. } => {
                self.notes.push(format!("Player refused: {reason:?}"));
            }
        }
    }

    fn on_partner_message(&mut self, from: u8, message: M) {
        match message.into_lobby() {
            Ok(LobbyPayload::GameReadiness(readiness)) => {
                if readiness != GameReadiness::NotLinked {
                    self.on_partner_game_presence(from, true);
                }
                if let Some(message) = M::from_game_readiness(readiness) {
                    self.relay_to_game(from, &message, None);
                }
            }
            Ok(payload) => self.lobby_inbox.push((from, payload)),
            Err(message) => {
                self.on_partner_game_presence(from, true);
                self.keep_for_a_late_game(from, &message);
                self.relay_to_game(from, &message, None);
            }
        }
    }

    fn on_member_pings(&mut self, pings: &[MemberPing]) {
        for ping in pings {
            if ping.slot == 0 {
                continue;
            }
            if let Some(partner) = self.partners.get_mut(&ping.slot) {
                partner.rtt = Some(Duration::from_millis(u64::from(ping.rtt_ms)));
            }
        }
        self.sync_members();
    }

    fn on_partner_joined(&mut self, slot: u8, name: String, peer: PeerId) {
        self.notes.push(format!("{name} joined (slot {slot})"));
        self.partners.insert(
            slot,
            Partner {
                slot,
                name,
                peer,
                rtt: None,
                direct_path: None,
                in_game: false,
            },
        );
        self.status.state = ConnectionState::Connected;
        self.status.own_slot = self
            .remote
            .as_ref()
            .and_then(|session| session.local_slot());
        self.last_path_info = None;
        self.sync_members();
        if self.status.game_linked && !self.game_welcomed {
            self.welcome_game();
        }
    }

    fn on_partner_game_presence(&mut self, slot: u8, in_game: bool) {
        let Some(partner) = self.partners.get_mut(&slot) else {
            return;
        };
        if partner.in_game == in_game {
            return;
        }
        partner.in_game = in_game;
        let name = partner.name.clone();
        self.sync_members();
        if in_game {
            self.share_own_readiness(slot);
            if self.status.game_linked {
                if !self.game_welcomed {
                    self.welcome_game();
                } else {
                    self.send_to_game(&M::from_link(LinkPayload::Member(Member { slot, name })));
                }
            }
        } else {
            self.kept_for_late_game.retain(|(from, _, _)| *from != slot);
            if self.status.game_linked {
                self.send_to_game(&M::from_link(LinkPayload::MemberLeft { slot }));
            }
        }
    }

    fn on_partner_left(&mut self, slot: u8, reason: LeaveReason) {
        let Some(partner) = self.partners.remove(&slot) else {
            return;
        };
        self.lobby_inbox.retain(|(from, _)| *from != slot);
        self.kept_for_late_game.retain(|(from, _, _)| *from != slot);
        self.notes
            .push(format!("{} left: {}", partner.name, reason.label()));
        let hosting = self
            .remote
            .as_ref()
            .is_some_and(|session| session.local_slot() == Some(0));
        if hosting {
            self.sync_members();
            if self.partners.is_empty() {
                self.status.state = ConnectionState::Hosting;
            }
            if partner.in_game {
                self.send_to_game(&M::from_link(LinkPayload::MemberLeft { slot }));
            }
            return;
        }
        if slot != 0 {
            self.sync_members();
            if partner.in_game {
                self.send_to_game(&M::from_link(LinkPayload::MemberLeft { slot }));
            }
            return;
        }
        self.remote = None;
        let message = format!("Host left: {}", reason.label());
        self.forget_session();
        self.status.state = ConnectionState::Failed(message);
        self.send_to_game(&M::from_link(LinkPayload::Bye));
    }
}
