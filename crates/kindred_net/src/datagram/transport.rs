use std::time::Instant;

use crate::datagram::fragment::split;
use crate::datagram::{MAX_DATAGRAM_BYTES, Reassembler};
use crate::progress::ProgressSink;
use crate::transport::{Channel, Invite, LinkStats, NetError, PeerId, Transport, TransportEvent};

/// Wraps a transport so unreliable messages may be up to `MAX_DATAGRAM_BYTES`, split into frames
/// the inner transport accepts. Both ends must use it: every unreliable message carries a fragment header.
/// Reliable messages pass through untouched and keep the inner limit.
pub struct FragmentingTransport<T> {
    inner: T,
    next_id: u16,
    reassembler: Reassembler,
}

impl<T: Transport> FragmentingTransport<T> {
    pub fn new(inner: T) -> Self {
        Self {
            inner,
            next_id: 0,
            reassembler: Reassembler::new(),
        }
    }

    pub fn into_inner(self) -> T {
        self.inner
    }
}

impl<T: Transport> Transport for FragmentingTransport<T> {
    fn local_peer(&self) -> PeerId {
        self.inner.local_peer()
    }

    fn host(&mut self) -> Result<Invite, NetError> {
        self.inner.host()
    }

    fn join(&mut self, invite: &Invite) -> Result<(), NetError> {
        self.inner.join(invite)
    }

    fn send(&mut self, to: PeerId, channel: Channel, payload: &[u8]) -> Result<(), NetError> {
        if channel == Channel::ReliableOrdered {
            return self.inner.send(to, channel, payload);
        }
        if payload.len() > MAX_DATAGRAM_BYTES {
            return Err(NetError::PayloadTooLarge {
                len: payload.len(),
                limit: MAX_DATAGRAM_BYTES,
            });
        }
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        for frame in split(id, payload)? {
            self.inner.send(to, channel, &frame)?;
        }
        Ok(())
    }

    fn poll(&mut self, out: &mut Vec<TransportEvent>) {
        let now = Instant::now();
        let mut events = Vec::new();
        self.inner.poll(&mut events);
        for event in events {
            match event {
                TransportEvent::Message {
                    from,
                    channel: Channel::UnreliableLatest,
                    payload,
                } => {
                    if let Some(payload) = self.reassembler.push(now, from, &payload) {
                        out.push(TransportEvent::Message {
                            from,
                            channel: Channel::UnreliableLatest,
                            payload,
                        });
                    }
                }
                TransportEvent::PeerDisconnected(peer, reason) => {
                    self.reassembler.forget_peer(peer);
                    out.push(TransportEvent::PeerDisconnected(peer, reason));
                }
                other => out.push(other),
            }
        }
        self.reassembler.expire(now);
    }

    fn link_stats(&self, peer: PeerId) -> Option<LinkStats> {
        self.inner.link_stats(peer)
    }

    fn disconnect(&mut self, peer: PeerId) {
        self.inner.disconnect(peer);
    }

    fn report_progress(&mut self, sink: ProgressSink) {
        self.inner.report_progress(sink);
    }
}
