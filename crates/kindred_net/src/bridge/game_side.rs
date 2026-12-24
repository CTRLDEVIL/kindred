use kindred_wire::{
    Envelope, LinkPayload, Member, Reject, Target, Welcome, WireError,
    decode_enveloped_ignoring_trailing, encode_enveloped, frame_enveloped,
};

use crate::bridge::{Bridge, BridgeGame};
use crate::{Channel, LINK_GAME_PEER, Transport, TransportEvent};

impl<M: BridgeGame> Bridge<M> {
    pub(super) fn pump_link(&mut self) {
        let mut incoming = Vec::new();
        self.link.poll(&mut incoming);
        for event in incoming {
            match event {
                TransportEvent::PeerConnected(_) => {
                    self.protocol_skew_said = false;
                    self.status.game_linked = true;
                    self.game_welcomed = false;
                    if let Some(session) = self.remote.as_mut() {
                        session.set_in_game(true);
                    }
                    self.sync_members();
                    self.notes
                        .push("your game linked to the launcher".to_owned());
                    self.welcome_game();
                    self.replay_the_partners_kept_messages();
                }
                TransportEvent::PeerDisconnected(_, reason) => {
                    self.status.game_linked = false;
                    self.game_welcomed = false;
                    self.own_readiness = None;
                    if let Some(session) = self.remote.as_mut() {
                        session.set_in_game(false);
                    }
                    self.sync_members();
                    self.notes
                        .push(format!("your game's link closed: {}", reason.label()));
                }
                TransportEvent::Message { payload, .. } => self.on_game_payload(&payload),
            }
        }
    }

    fn on_game_payload(&mut self, payload: &[u8]) {
        let (envelope, message, extra) = match decode_enveloped_ignoring_trailing::<M>(payload) {
            Ok(framed) => framed,
            Err(error) => {
                self.note_refused("undecodable game message", &error);
                return;
            }
        };
        if let Ok(link) = message.clone().into_link() {
            if let LinkPayload::Hello(hello) = link {
                self.check_game_protocol(hello.version);
            }
            return;
        }
        if message.game_readiness().is_some() {
            self.own_readiness = Some(message.clone());
        }
        let Some(session) = self.remote.as_mut().filter(|_| !self.partners.is_empty()) else {
            return;
        };
        let kind = message.kind_name();
        let sent = match (envelope.to, extra > 0, message.ordered_tick().is_some()) {
            (to, true, _) => {
                session.send_unchanged(to, &message, &payload[envelope.wire_len()..])
            }
            (Target::Slot(target), false, true) => session.send_ordered_to(target, &message),
            (Target::Slot(target), false, false) => session.send_relayed_to(target, &message),
            (Target::Slots(mask), false, true) => session.send_ordered_to_mask(mask, &message),
            (Target::Slots(mask), false, false) => session.send_relayed_to_mask(mask, &message),
            (Target::Everyone, false, true) => session.send_ordered(&message),
            (Target::Everyone, false, false) => session.send_relayed(&message),
        };
        if let Err(error) = sent {
            self.note_refused(kind, &error);
        }
    }

    pub(super) fn welcome_game(&mut self) {
        let own_slot = self.remote.as_ref().and_then(|session| session.local_slot());
        let Some(own_slot) = own_slot.filter(|slot| *slot == 0 || !self.partners.is_empty()) else {
            if let Some(reason) = self.last_reject {
                self.send_to_game(&M::from_link(LinkPayload::Reject(Reject { reason })));
            }
            return;
        };
        let host_name = if own_slot == 0 {
            self.name.clone()
        } else {
            self.partners
                .get(&0)
                .map(|host| host.name.clone())
                .unwrap_or_default()
        };
        let rules = self
            .remote
            .as_ref()
            .map_or(self.rules, |session| session.rules());
        self.send_to_game(&M::from_link(LinkPayload::Welcome(Welcome {
            version: M::PROTOCOL_VERSION,
            slot: own_slot,
            host_name,
            rules,
        })));
        self.game_welcomed = true;
        let members: Vec<(u8, String)> = self
            .partners
            .values()
            .filter(|partner| partner.in_game)
            .map(|partner| (partner.slot, partner.name.clone()))
            .collect();
        for (slot, name) in members {
            self.send_to_game(&M::from_link(LinkPayload::Member(Member { slot, name })));
        }
    }

    fn replay_the_partners_kept_messages(&mut self) {
        if self.partners.is_empty() {
            return;
        }
        for (from, kind, message) in self.kept_for_late_game.clone() {
            if !self
                .partners
                .get(&from)
                .is_some_and(|partner| partner.in_game)
            {
                continue;
            }
            self.notes.push(format!(
                "gave your game the partner's {kind} it missed while it was starting"
            ));
            self.relay_to_game(from, &message, None);
        }
    }

    pub(super) fn keep_for_a_late_game(&mut self, from: u8, message: &M) {
        if message.clears_kept_messages() {
            self.kept_for_late_game
                .retain(|(sender, _, _)| *sender != from);
        }
        if !message.keep_for_late_game() {
            return;
        }
        let kind = message.kind_name();
        match self
            .kept_for_late_game
            .iter_mut()
            .find(|(sender, k, _)| *sender == from && *k == kind)
        {
            Some((_, _, kept)) => *kept = message.clone(),
            None => self.kept_for_late_game.push((from, kind, message.clone())),
        }
    }

    pub(super) fn own_slot(&self) -> u8 {
        self.remote
            .as_ref()
            .and_then(|session| session.local_slot())
            .unwrap_or(0)
    }

    pub(super) fn relay_to_game(&mut self, from: u8, message: &M, original: Option<&[u8]>) {
        let envelope = Envelope {
            from,
            to: Target::Everyone,
        };
        let framed = match original {
            Some(body) => frame_enveloped(&envelope, body),
            None => encode_enveloped(&envelope, message),
        };
        let bytes = match framed {
            Ok(bytes) => bytes,
            Err(error) => {
                self.note_refused(message.kind_name(), &error);
                return;
            }
        };
        let channel = if message.is_latest_wins() {
            Channel::UnreliableLatest
        } else {
            Channel::ReliableOrdered
        };
        let _ = self.link.send(LINK_GAME_PEER, channel, &bytes);
    }

    pub(super) fn share_own_readiness(&mut self, slot: u8) {
        let (Some(readiness), Some(session)) = (self.own_readiness.clone(), self.remote.as_mut())
        else {
            return;
        };
        let _ = session.send_relayed_to(slot, &readiness);
    }

    fn check_game_protocol(&mut self, game_protocol: u16) {
        if game_protocol == M::PROTOCOL_VERSION || self.protocol_skew_said {
            return;
        }
        self.protocol_skew_said = true;
        self.notes.push(format!(
            "the game speaks protocol {game_protocol}, this launcher {}: restart the launcher after a build update",
            M::PROTOCOL_VERSION
        ));
    }

    pub(super) fn note_refused(&mut self, kind: &str, error: &WireError) {
        if self.last_refused.as_deref() == Some(kind) {
            return;
        }
        self.last_refused = Some(kind.to_owned());
        self.notes.push(format!("refused {kind}: {error}"));
    }
}
