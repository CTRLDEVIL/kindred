use std::sync::atomic::{AtomicUsize, Ordering};

use kindred_hook::panels::{
    PANEL_INBOUND_BYTES_CAPACITY, PANEL_QUEUE_CAPACITY, PANEL_SEND_MALFORMED, PANEL_SEND_OVERFLOW,
    PanelHub, PanelInvoke, PanelItem, PanelPage, PanelReply, PanelSchema, PanelValue, ToGameEvent,
    ToOverlayEvent,
};
use kindred_panel_wire::{
    Hello, ListEntries, PROTOCOL_VERSION, PanelOpen, Reply, Schema, ToGame, ToOverlay, Value,
    Values, decode_frame, encode_frame_to_vec,
};

const SCRATCH_BYTES: usize = 256;
const BUTTON_ID: u32 = 7;
const OVERFLOW_EXTRA: usize = 10;

static LOGGED_LINES: AtomicUsize = AtomicUsize::new(0);

fn count_log(_line: &str) {
    LOGGED_LINES.fetch_add(1, Ordering::SeqCst);
}

fn schema() -> PanelSchema {
    PanelSchema::new(
        3,
        vec![PanelPage::new(
            1,
            "Page",
            vec![
                PanelItem::button(BUTTON_ID, "Go"),
                PanelItem::toggle(8, "Flag", true),
            ],
        )],
    )
}

fn invoke(request_id: u32) -> PanelInvoke {
    PanelInvoke {
        request_id,
        item_id: BUTTON_ID,
        value: PanelValue::Unit,
    }
}

fn wire_schema_frame(protocol: u16) -> Vec<u8> {
    let message = ToOverlay::Schema(Schema {
        protocol,
        revision: 3,
        pages: vec![kindred_panel_wire::Page {
            id: 1,
            title: "Page",
            items: vec![kindred_panel_wire::Item {
                id: BUTTON_ID,
                label: "Go",
                kind: kindred_panel_wire::ItemKind::Button,
            }],
        }],
    });
    encode_frame_to_vec(&message).expect("frame fits")
}

fn read_game_frame(hub: &PanelHub) -> Option<ToGameEvent> {
    let mut scratch = [0_u8; SCRATCH_BYTES];
    let len = hub.next_game_frame(&mut scratch);
    if len == 0 {
        return None;
    }
    let len = usize::try_from(len).expect("a frame was written");
    let (message, used) = decode_frame::<ToGame>(&scratch[..len]).expect("a whole frame");
    assert_eq!(used, len);
    Some(match message {
        ToGame::Hello(hello) => {
            assert_eq!(hello, Hello::CURRENT);
            ToGameEvent::Hello
        }
        ToGame::Invoke(wire) => ToGameEvent::Invoke(PanelInvoke {
            request_id: wire.request_id,
            item_id: wire.item_id,
            value: PanelValue::from_wire(&wire.value),
        }),
        ToGame::PanelOpen(PanelOpen(open)) => ToGameEvent::PanelOpen(open),
    })
}

#[test]
fn the_game_side_api_reaches_the_overlay_in_order() {
    let hub = PanelHub::new();
    hub.set_schema(schema());
    hub.push_values(vec![(8, PanelValue::Bool(false))]);
    hub.push_list_entries(9, vec![(1, "one".to_owned())]);
    hub.reply(4, false, "no");
    assert_eq!(
        hub.take_overlay_events(),
        vec![
            ToOverlayEvent::Schema(schema()),
            ToOverlayEvent::Values(vec![(8, PanelValue::Bool(false))]),
            ToOverlayEvent::ListEntries {
                item_id: 9,
                entries: vec![(1, "one".to_owned())],
            },
            ToOverlayEvent::Reply(PanelReply {
                request_id: 4,
                ok: false,
                message: "no".to_owned(),
            }),
        ]
    );
    assert!(hub.take_overlay_events().is_empty());
}

#[test]
fn a_replaced_schema_arrives_after_the_first() {
    let hub = PanelHub::new();
    hub.set_schema(schema());
    hub.set_schema(PanelSchema::new(4, Vec::new()));
    let events = hub.take_overlay_events();
    assert_eq!(events.len(), 2);
    assert_eq!(
        events[1],
        ToOverlayEvent::Schema(PanelSchema::new(4, Vec::new()))
    );
}

#[test]
fn invokes_reach_the_game_after_a_hello() {
    let hub = PanelHub::new();
    hub.set_schema(schema());
    hub.send_invoke(invoke(1));
    hub.send_invoke(invoke(2));
    assert_eq!(
        hub.take_events(),
        vec![
            ToGameEvent::Hello,
            ToGameEvent::Invoke(invoke(1)),
            ToGameEvent::Invoke(invoke(2)),
        ]
    );
    hub.send_invoke(invoke(3));
    assert_eq!(hub.take_invokes(), vec![invoke(3)]);
    assert!(hub.take_events().is_empty());
}

#[test]
fn the_game_hears_every_open_and_close_once_it_is_attached() {
    let hub = PanelHub::new();
    hub.set_panel_open(true);
    hub.set_schema(schema());
    assert_eq!(
        hub.take_events(),
        vec![ToGameEvent::Hello, ToGameEvent::PanelOpen(true)]
    );
    hub.set_panel_open(true);
    hub.set_panel_open(false);
    hub.set_panel_open(true);
    assert_eq!(
        hub.take_events(),
        vec![ToGameEvent::PanelOpen(false), ToGameEvent::PanelOpen(true)]
    );
}

#[test]
fn an_invoke_before_the_game_listens_waits_behind_a_hello() {
    let hub = PanelHub::new();
    hub.set_panel_open(true);
    hub.set_panel_open(false);
    hub.send_invoke(invoke(1));
    assert_eq!(hub.overflow_counts().to_game, 0);
    assert_eq!(
        hub.take_events(),
        vec![ToGameEvent::Hello, ToGameEvent::Invoke(invoke(1))]
    );
}

#[test]
fn frames_from_a_fake_game_become_overlay_events() {
    let hub = PanelHub::new();
    let mut bytes = wire_schema_frame(PROTOCOL_VERSION);
    bytes.extend(
        encode_frame_to_vec(&ToOverlay::Values(Values(vec![(8, Value::Bool(true))]))).unwrap(),
    );
    bytes.extend(
        encode_frame_to_vec(&ToOverlay::ListEntries(ListEntries {
            item_id: 9,
            entries: vec![(1, "one")],
        }))
        .unwrap(),
    );
    bytes.extend(
        encode_frame_to_vec(&ToOverlay::Reply(Reply {
            request_id: 5,
            ok: true,
            message: "done",
        }))
        .unwrap(),
    );
    assert_eq!(hub.accept_frames(&bytes), 4);
    let events = hub.take_overlay_events();
    assert_eq!(events.len(), 4);
    assert!(matches!(&events[0], ToOverlayEvent::Schema(found) if found.revision == 3));
    assert_eq!(
        events[3],
        ToOverlayEvent::Reply(PanelReply {
            request_id: 5,
            ok: true,
            message: "done".to_owned(),
        })
    );
}

#[test]
fn a_frame_split_across_sends_is_joined() {
    let hub = PanelHub::new();
    let bytes = wire_schema_frame(PROTOCOL_VERSION);
    let (first, rest) = bytes.split_at(2);
    assert_eq!(hub.accept_frames(first), 0);
    let (second, third) = rest.split_at(rest.len() / 2);
    assert_eq!(hub.accept_frames(second), 0);
    assert!(hub.take_overlay_events().is_empty());
    assert_eq!(hub.accept_frames(third), 1);
    assert_eq!(hub.take_overlay_events().len(), 1);
}

#[test]
fn a_frame_and_the_start_of_the_next_in_one_send() {
    let hub = PanelHub::new();
    let bytes = wire_schema_frame(PROTOCOL_VERSION);
    let mut joined = bytes.clone();
    joined.extend_from_slice(&bytes[..3]);
    assert_eq!(hub.accept_frames(&joined), 1);
    assert_eq!(hub.accept_frames(&bytes[3..]), 1);
    assert_eq!(hub.take_overlay_events().len(), 2);
}

#[test]
fn a_frame_of_another_protocol_is_counted_and_skipped() {
    let hub = PanelHub::new();
    let mut bytes = wire_schema_frame(PROTOCOL_VERSION + 1);
    bytes.extend(wire_schema_frame(PROTOCOL_VERSION));
    assert_eq!(hub.accept_frames(&bytes), 1);
    assert_eq!(hub.overflow_counts().malformed_frames, 1);
    assert_eq!(hub.take_overlay_events().len(), 1);
}

#[test]
fn a_garbage_payload_is_skipped_and_the_stream_goes_on() {
    let hub = PanelHub::new();
    let mut bytes = vec![3, 0, 0, 0, 0xff, 0xff, 0xff];
    bytes.extend(wire_schema_frame(PROTOCOL_VERSION));
    assert_eq!(hub.accept_frames(&bytes), 1);
    assert_eq!(hub.overflow_counts().malformed_frames, 1);
}

#[test]
fn an_oversize_header_resets_the_stream() {
    let hub = PanelHub::new();
    assert_eq!(
        hub.accept_frames(&[0xff, 0xff, 0xff, 0xff]),
        PANEL_SEND_MALFORMED
    );
    assert_eq!(hub.accept_frames(&wire_schema_frame(PROTOCOL_VERSION)), 1);
}

#[test]
fn bytes_past_the_inbound_limit_are_dropped_and_counted() {
    let hub = PanelHub::new();
    let flood = vec![0_u8; PANEL_INBOUND_BYTES_CAPACITY + 1];
    assert_eq!(hub.accept_frames(&flood), PANEL_SEND_OVERFLOW);
    assert_eq!(hub.overflow_counts().inbound_bytes, 1);
    assert_eq!(hub.accept_frames(&wire_schema_frame(PROTOCOL_VERSION)), 1);
}

#[test]
fn the_overlay_queue_is_bounded_and_counts_what_it_drops() {
    let hub = PanelHub::with_logger(count_log);
    let before = LOGGED_LINES.load(Ordering::SeqCst);
    for number in 0..PANEL_QUEUE_CAPACITY + OVERFLOW_EXTRA {
        hub.reply(u32::try_from(number).unwrap(), true, "");
    }
    assert_eq!(hub.overflow_counts().to_overlay, OVERFLOW_EXTRA as u64);
    assert_eq!(hub.take_overlay_events().len(), PANEL_QUEUE_CAPACITY);
    assert!(LOGGED_LINES.load(Ordering::SeqCst) > before);
    hub.reply(1, true, "");
    assert_eq!(hub.take_overlay_events().len(), 1);
}

#[test]
fn a_full_overlay_queue_refuses_a_send_and_says_so() {
    let hub = PanelHub::new();
    for _ in 0..PANEL_QUEUE_CAPACITY {
        hub.reply(1, true, "");
    }
    assert_eq!(
        hub.accept_frames(&wire_schema_frame(PROTOCOL_VERSION)),
        PANEL_SEND_OVERFLOW
    );
    assert_eq!(hub.overflow_counts().to_overlay, 1);
}

#[test]
fn the_game_queue_is_bounded_and_counts_what_it_drops() {
    let hub = PanelHub::new();
    hub.set_schema(schema());
    for number in 0..PANEL_QUEUE_CAPACITY + OVERFLOW_EXTRA {
        hub.send_invoke(invoke(u32::try_from(number).unwrap()));
    }
    let dropped = hub.overflow_counts().to_game;
    assert_eq!(dropped, OVERFLOW_EXTRA as u64 + 1);
    assert_eq!(hub.take_events().len(), PANEL_QUEUE_CAPACITY);
}

#[test]
fn the_game_reads_frames_one_at_a_time_and_gets_zero_when_none() {
    let hub = PanelHub::new();
    hub.set_schema(schema());
    hub.set_panel_open(true);
    hub.send_invoke(PanelInvoke {
        request_id: 9,
        item_id: BUTTON_ID,
        value: PanelValue::Text("hi".to_owned()),
    });
    assert_eq!(read_game_frame(&hub), Some(ToGameEvent::Hello));
    assert_eq!(read_game_frame(&hub), Some(ToGameEvent::PanelOpen(true)));
    assert_eq!(
        read_game_frame(&hub),
        Some(ToGameEvent::Invoke(PanelInvoke {
            request_id: 9,
            item_id: BUTTON_ID,
            value: PanelValue::Text("hi".to_owned()),
        }))
    );
    assert_eq!(read_game_frame(&hub), None);
}

#[test]
fn a_small_read_buffer_gets_the_size_needed_and_keeps_the_frame() {
    let hub = PanelHub::new();
    hub.set_schema(schema());
    hub.send_invoke(PanelInvoke {
        request_id: 1,
        item_id: BUTTON_ID,
        value: PanelValue::Text("a longer text".to_owned()),
    });
    assert!(read_game_frame(&hub).is_some());
    let mut tiny = [0_u8; 4];
    let needed = hub.next_game_frame(&mut tiny);
    assert!(needed < -4, "needed {needed}");
    let mut exact = vec![0_u8; usize::try_from(-needed).unwrap()];
    assert_eq!(hub.next_game_frame(&mut exact), -needed);
    let (message, _) = decode_frame::<ToGame>(&exact).unwrap();
    assert!(matches!(message, ToGame::Invoke(wire) if wire.request_id == 1));
    assert_eq!(hub.next_game_frame(&mut exact), 0);
}

#[test]
fn a_zero_length_buffer_still_reports_the_size_needed() {
    let hub = PanelHub::new();
    assert!(hub.next_game_frame(&mut []) < 0);
}

#[test]
fn many_threads_can_push_and_take_together() {
    let hub = std::sync::Arc::new(PanelHub::new());
    let workers: Vec<_> = (0..4)
        .map(|_| {
            let hub = std::sync::Arc::clone(&hub);
            std::thread::spawn(move || {
                for number in 0..50 {
                    hub.push_values(vec![(number, PanelValue::Unit)]);
                    hub.send_invoke(invoke(number));
                    let _ = hub.take_invokes();
                }
            })
        })
        .collect();
    for worker in workers {
        worker.join().expect("worker finished");
    }
    let counts = hub.overflow_counts();
    assert_eq!(counts.malformed_frames, 0);
    let received = hub.take_overlay_events().len() as u64 + counts.to_overlay;
    assert_eq!(received, 200);
}
