use std::sync::Arc;

use kindred_overlay_client::{
    GameMessage, GameValue, OverlayConfig, SendError, StartError, start_with,
};
use kindred_panel_wire::{Hello, Invoke, PanelOpen, ToGame, ToOverlay, Value, encode_frame_to_vec};

use crate::fake_exports::FakeExports;

#[test]
fn start_passes_the_rendered_config() {
    let fake = FakeExports::shared();
    let config = OverlayConfig::new().log("x.log");
    start_with(fake.clone(), &config).expect("starts");
    assert_eq!(
        *fake.started_with.lock().unwrap(),
        vec![b"log=x.log\n".to_vec()]
    );
}

#[test]
fn already_started_still_gives_an_overlay() {
    let fake = Arc::new(FakeExports {
        start_code: 1,
        ..FakeExports::default()
    });
    assert!(start_with(fake, &OverlayConfig::new()).is_ok());
}

#[test]
fn start_failure_is_an_error() {
    let fake = Arc::new(FakeExports {
        start_code: -2,
        ..FakeExports::default()
    });
    assert!(matches!(
        start_with(fake, &OverlayConfig::new()),
        Err(StartError::BadConfig)
    ));
}

#[test]
fn recv_on_an_empty_queue_is_none() {
    let fake = FakeExports::shared();
    let mut panel = start_with(fake, &OverlayConfig::new()).unwrap().panel();
    assert_eq!(panel.recv(), None);
}

#[test]
fn recv_decodes_each_message_kind_in_order() {
    let fake = FakeExports::shared();
    fake.queue(encode_frame_to_vec(&ToGame::Hello(Hello::CURRENT)).unwrap());
    fake.queue(encode_frame_to_vec(&ToGame::PanelOpen(PanelOpen(true))).unwrap());
    fake.queue(
        encode_frame_to_vec(&ToGame::Invoke(Invoke {
            request_id: 7,
            item_id: 3,
            value: Value::Text("hi"),
        }))
        .unwrap(),
    );
    let mut panel = start_with(fake, &OverlayConfig::new()).unwrap().panel();
    assert_eq!(panel.recv(), Some(GameMessage::Hello(Hello::CURRENT)));
    assert_eq!(panel.recv(), Some(GameMessage::PanelOpen(true)));
    assert_eq!(
        panel.recv(),
        Some(GameMessage::Invoke {
            request_id: 7,
            item_id: 3,
            value: GameValue::Text("hi".to_owned()),
        })
    );
    assert_eq!(panel.recv(), None);
}

#[test]
fn recv_grows_the_buffer_when_the_frame_is_larger() {
    let fake = FakeExports::shared();
    let long_text = "x".repeat(10_000);
    fake.queue(
        encode_frame_to_vec(&ToGame::Invoke(Invoke {
            request_id: 1,
            item_id: 2,
            value: Value::Text(&long_text),
        }))
        .unwrap(),
    );
    let mut panel = start_with(fake.clone(), &OverlayConfig::new())
        .unwrap()
        .panel();
    let before = panel.buffer_bytes();
    let message = panel.recv().expect("decodes after growing");
    assert_eq!(
        message,
        GameMessage::Invoke {
            request_id: 1,
            item_id: 2,
            value: GameValue::Text(long_text),
        }
    );
    assert!(panel.buffer_bytes() > before);
    let capacities = fake.recv_capacities.lock().unwrap().clone();
    assert_eq!(capacities.len(), 2);
    assert!(capacities[1] > capacities[0]);
}

#[test]
fn recv_skips_a_malformed_frame() {
    let fake = FakeExports::shared();
    fake.queue(vec![2, 0, 0, 0, 0xFF, 0xFF]);
    fake.queue(encode_frame_to_vec(&ToGame::Hello(Hello::CURRENT)).unwrap());
    let mut panel = start_with(fake, &OverlayConfig::new()).unwrap().panel();
    assert_eq!(panel.recv(), Some(GameMessage::Hello(Hello::CURRENT)));
}

#[test]
fn send_encodes_a_frame_and_reports_the_code() {
    let fake = FakeExports::shared();
    let panel = start_with(fake.clone(), &OverlayConfig::new())
        .unwrap()
        .panel();
    let message = ToOverlay::Reply(kindred_panel_wire::Reply {
        request_id: 5,
        ok: true,
        message: "done",
    });
    panel.send(&message).expect("sends");
    assert_eq!(
        *fake.sent.lock().unwrap(),
        vec![encode_frame_to_vec(&message).unwrap()]
    );
}

#[test]
fn send_maps_an_overflow_code() {
    let fake = Arc::new(FakeExports {
        send_code: -2,
        ..FakeExports::default()
    });
    let panel = start_with(fake, &OverlayConfig::new()).unwrap().panel();
    let message = ToOverlay::Reply(kindred_panel_wire::Reply {
        request_id: 5,
        ok: true,
        message: "done",
    });
    assert_eq!(panel.send(&message), Err(SendError::Overflow));
}
