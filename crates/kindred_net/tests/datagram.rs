use std::time::{Duration, Instant};

use kindred_net::{
    Channel, FRAGMENT_DATA_BYTES, FragmentingTransport, LoopbackNetwork, LoopbackTransport,
    MAX_DATAGRAM_BYTES, MAX_PENDING_DATAGRAMS, NetError, PeerId, REASSEMBLY_TIMEOUT, Reassembler,
    Transport, TransportEvent,
};

fn pattern(len: usize) -> Vec<u8> {
    (0..len).map(|index| (index % 251) as u8).collect()
}

fn pair() -> (
    FragmentingTransport<LoopbackTransport>,
    FragmentingTransport<LoopbackTransport>,
) {
    let network = LoopbackNetwork::new();
    let mut host = network.endpoint();
    let mut guest = network.endpoint();
    let invite = host.host().expect("host issues an invite");
    guest.join(&invite).expect("guest joins");
    (
        FragmentingTransport::new(host),
        FragmentingTransport::new(guest),
    )
}

fn messages(transport: &mut impl Transport) -> Vec<Vec<u8>> {
    let mut events = Vec::new();
    transport.poll(&mut events);
    events
        .into_iter()
        .filter_map(|event| match event {
            TransportEvent::Message { payload, .. } => Some(payload),
            _ => None,
        })
        .collect()
}

fn frames_of(payload: &[u8]) -> Vec<Vec<u8>> {
    let network = LoopbackNetwork::new();
    let mut a = network.endpoint();
    let mut b = network.endpoint();
    let invite = a.host().expect("invite");
    b.join(&invite).expect("join");
    let mut sender = FragmentingTransport::new(a);
    let mut raw = b;
    let mut events = Vec::new();
    raw.poll(&mut events);
    sender
        .send(raw.local_peer(), Channel::UnreliableLatest, payload)
        .expect("sends");
    events.clear();
    raw.poll(&mut events);
    events
        .into_iter()
        .filter_map(|event| match event {
            TransportEvent::Message { payload, .. } => Some(payload),
            _ => None,
        })
        .collect()
}

#[test]
fn a_datagram_of_the_maximum_size_arrives_whole() {
    let (mut host, mut guest) = pair();
    let payload = pattern(MAX_DATAGRAM_BYTES);
    host.send(guest.local_peer(), Channel::UnreliableLatest, &payload)
        .expect("sends");
    assert_eq!(messages(&mut guest), vec![payload]);
}

#[test]
fn small_and_empty_datagrams_arrive_whole() {
    let (mut host, mut guest) = pair();
    for payload in [vec![], vec![7u8], pattern(FRAGMENT_DATA_BYTES)] {
        host.send(guest.local_peer(), Channel::UnreliableLatest, &payload)
            .expect("sends");
        assert_eq!(messages(&mut guest), vec![payload]);
    }
}

#[test]
fn a_datagram_over_the_maximum_is_refused() {
    let (mut host, guest) = pair();
    let error = host
        .send(
            guest.local_peer(),
            Channel::UnreliableLatest,
            &pattern(MAX_DATAGRAM_BYTES + 1),
        )
        .expect_err("too large");
    assert_eq!(
        error,
        NetError::PayloadTooLarge {
            len: MAX_DATAGRAM_BYTES + 1,
            limit: MAX_DATAGRAM_BYTES
        }
    );
}

#[test]
fn reliable_messages_keep_the_inner_limit() {
    let (mut host, guest) = pair();
    let error = host
        .send(
            guest.local_peer(),
            Channel::ReliableOrdered,
            &pattern(MAX_DATAGRAM_BYTES),
        )
        .expect_err("reliable stays capped");
    assert!(matches!(error, NetError::PayloadTooLarge { .. }));
}

#[test]
fn fragments_arriving_in_order_rebuild_the_datagram() {
    let payload = pattern(MAX_DATAGRAM_BYTES);
    let frames = frames_of(&payload);
    assert!(frames.len() > 1);
    let mut reassembler = Reassembler::new();
    let now = Instant::now();
    let from = PeerId([1; 32]);
    let mut done = None;
    for frame in &frames {
        done = reassembler.push(now, from, frame);
    }
    assert_eq!(done, Some(payload));
    assert_eq!(reassembler.pending_count(), 0);
}

#[test]
fn fragments_arriving_out_of_order_rebuild_the_datagram() {
    let payload = pattern(MAX_DATAGRAM_BYTES);
    let mut frames = frames_of(&payload);
    frames.reverse();
    let mut reassembler = Reassembler::new();
    let now = Instant::now();
    let from = PeerId([1; 32]);
    let results: Vec<_> = frames
        .iter()
        .map(|frame| reassembler.push(now, from, frame))
        .collect();
    assert_eq!(results.last().cloned().flatten(), Some(payload));
    assert!(results[..results.len() - 1].iter().all(Option::is_none));
}

#[test]
fn a_duplicate_fragment_does_not_complete_the_datagram() {
    let frames = frames_of(&pattern(MAX_DATAGRAM_BYTES));
    let mut reassembler = Reassembler::new();
    let now = Instant::now();
    let from = PeerId([1; 32]);
    assert_eq!(reassembler.push(now, from, &frames[0]), None);
    assert_eq!(reassembler.push(now, from, &frames[0]), None);
    assert_eq!(reassembler.pending_count(), 1);
}

#[test]
fn a_datagram_missing_a_fragment_is_dropped_after_the_timeout() {
    let frames = frames_of(&pattern(MAX_DATAGRAM_BYTES));
    let mut reassembler = Reassembler::new();
    let start = Instant::now();
    let from = PeerId([1; 32]);
    assert_eq!(reassembler.push(start, from, &frames[0]), None);
    assert_eq!(reassembler.push(start, from, &frames[2]), None);
    reassembler.expire(start + REASSEMBLY_TIMEOUT - Duration::from_millis(1));
    assert_eq!(reassembler.pending_count(), 1);
    reassembler.expire(start + REASSEMBLY_TIMEOUT);
    assert_eq!(reassembler.pending_count(), 0);
    assert_eq!(reassembler.push(start, from, &frames[1]), None);
}

#[test]
fn a_lost_fragment_over_the_transport_delivers_nothing() {
    let (mut host, mut guest) = pair();
    let payload = pattern(MAX_DATAGRAM_BYTES);
    let frames = frames_of(&payload);
    let mut reassembler = Reassembler::new();
    let now = Instant::now();
    let from = host.local_peer();
    for frame in frames.iter().skip(1) {
        assert_eq!(reassembler.push(now, from, frame), None);
    }
    host.send(guest.local_peer(), Channel::UnreliableLatest, b"next")
        .expect("sends");
    assert_eq!(messages(&mut guest), vec![b"next".to_vec()]);
}

#[test]
fn pending_datagrams_are_bounded() {
    let frames = frames_of(&pattern(MAX_DATAGRAM_BYTES));
    let mut reassembler = Reassembler::new();
    let now = Instant::now();
    for sender in 0..(MAX_PENDING_DATAGRAMS as u8 + 5) {
        reassembler.push(now, PeerId([sender; 32]), &frames[0]);
    }
    assert_eq!(reassembler.pending_count(), MAX_PENDING_DATAGRAMS);
}

#[test]
fn malformed_frames_are_ignored() {
    let mut reassembler = Reassembler::new();
    let now = Instant::now();
    let from = PeerId([1; 32]);
    for frame in [
        &[][..],
        &[0, 0, 0][..],
        &[0, 0, 5, 2, 1][..],
        &[0, 0, 0, 0][..],
    ] {
        assert_eq!(reassembler.push(now, from, frame), None);
    }
    assert_eq!(reassembler.pending_count(), 0);
}
