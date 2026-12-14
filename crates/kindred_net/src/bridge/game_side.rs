use kindred_wire::{
    ENVELOPE_BYTES, Envelope, LinkPayload, Member, Reject, Welcome, WireError,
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
                    self.notes
                        .push("your game linked to the launcher".to_owned());
                    self.welcome_game();
                    self.replay_the_partners_kept_messages();
                }
                TransportEvent::PeerDisconnected(_, reason) => {
                    self.status.game_linked = false;
                    self.notes
                        .push(format!("your game's link closed: {}", reason.label()));
                }
                TransportEvent::Message { payload, .. } => self.on_game_payload(&payload),
            }
        }
    }

    fn on_game_payload(&mut self, payload: &[u8]) {
        let (_, message, extra) = match decode_enveloped_ignoring_trailing::<M>(payload) {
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
        let Some(session) = self.remote.as_mut().filter(|_| self.partner.is_some()) else {
            return;
        };
        let kind = message.kind_name();
        let sent = if extra > 0 {
            session.send_unchanged(None, &message, &payload[ENVELOPE_BYTES..])
        } else if message.ordered_tick().is_some() {
            session.send_ordered(&message)
        } else {
            session.send_relayed(&message)
        };
        if let Err(error) = sent {
            self.note_refused(kind, &error);
        }
    }

    pub(super) fn welcome_game(&mut self) {
        let Some(partner) = self.partner.clone() else {
            if let Some(reason) = self.last_reject {
                self.send_to_game(&M::from_link(LinkPayload::Reject(Reject { reason })));
            }
            return;
        };
        let own_slot = self.own_slot();
        let host_name = if own_slot == 0 {
            self.name.clone()
        } else {
            partner.name.clone()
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
        self.send_to_game(&M::from_link(LinkPayload::Member(Member {
            slot: partner.slot,
            name: partner.name,
        })));
    }

    fn replay_the_partners_kept_messages(&mut self) {
        let Some(partner) = self.partner.as_ref().map(|partner| partner.slot) else {
            return;
        };
        for (kind, message) in self.kept_for_late_game.clone() {
            self.notes.push(format!(
                "gave your game the partner's {kind} it missed while it was starting"
            ));
            self.relay_to_game(partner, &message, None);
        }
    }

    pub(super) fn keep_for_a_late_game(&mut self, message: &M) {
        if message.clears_kept_messages() {
            self.kept_for_late_game.clear();
        }
        if !message.keep_for_late_game() {
            return;
        }
        let kind = message.kind_name();
        match self.kept_for_late_game.iter_mut().find(|(k, _)| *k == kind) {
            Some((_, kept)) => *kept = message.clone(),
            None => self.kept_for_late_game.push((kind, message.clone())),
        }
    }

    pub(super) fn own_slot(&self) -> u8 {
        self.remote
            .as_ref()
            .and_then(|session| session.local_slot())
            .unwrap_or(0)
    }

    pub(super) fn relay_to_game(&mut self, from: u8, message: &M, original: Option<&[u8]>) {
        let envelope = Envelope { from, to: None };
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

    pub(super) fn share_own_readiness(&mut self) {
        let (Some(readiness), Some(session)) = (self.own_readiness.clone(), self.remote.as_mut())
        else {
            return;
        };
        let _ = session.send_relayed(&readiness);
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
