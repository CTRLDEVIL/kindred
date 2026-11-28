use kindred_panel_wire::{
    FRAME_HEADER_BYTES, FrameError, Hello, MAX_FRAME_PAYLOAD_BYTES, PanelOpen, ToGame,
    decode_frame, encode_frame, encode_frame_to_vec, peek_frame_len,
};

#[test]
fn caller_buffer_encode_matches_vec_encode() {
    let message = ToGame::Hello(Hello::CURRENT);
    let mut buf = [0u8; 64];
    let used = encode_frame(&message, &mut buf).expect("encodes");
    assert_eq!(&buf[..used], encode_frame_to_vec(&message).unwrap());
    assert_eq!(
        &buf[..FRAME_HEADER_BYTES],
        &((used - 4) as u32).to_le_bytes()
    );
}

#[test]
fn small_buffer_is_rejected() {
    let message = ToGame::Hello(Hello::CURRENT);
    assert_eq!(
        encode_frame(&message, &mut [0u8; 3]),
        Err(FrameError::BufferTooSmall)
    );
    assert_eq!(
        encode_frame(&message, &mut [0u8; 5]),
        Err(FrameError::BufferTooSmall)
    );
}

#[test]
fn every_truncation_is_incomplete() {
    let frame = encode_frame_to_vec(&ToGame::PanelOpen(PanelOpen(true))).unwrap();
    for cut in 0..frame.len() {
        assert_eq!(
            decode_frame::<ToGame>(&frame[..cut]),
            Err(FrameError::Incomplete),
            "cut at {cut}"
        );
    }
}

#[test]
fn oversize_length_is_rejected_before_the_payload_arrives() {
    let header = ((MAX_FRAME_PAYLOAD_BYTES + 1) as u32).to_le_bytes();
    assert_eq!(
        peek_frame_len(&header),
        Err(FrameError::Oversize {
            len: MAX_FRAME_PAYLOAD_BYTES + 1
        })
    );
    assert_eq!(
        decode_frame::<ToGame>(&header),
        Err(FrameError::Oversize {
            len: MAX_FRAME_PAYLOAD_BYTES + 1
        })
    );
}

#[test]
fn oversize_encode_is_rejected() {
    let text = "a".repeat(MAX_FRAME_PAYLOAD_BYTES + 8);
    let message = ToGame::Invoke(kindred_panel_wire::Invoke {
        request_id: 1,
        item_id: 1,
        value: kindred_panel_wire::Value::Text(&text),
    });
    assert!(matches!(
        encode_frame_to_vec(&message),
        Err(FrameError::Oversize { .. })
    ));
    let mut buf = vec![0u8; MAX_FRAME_PAYLOAD_BYTES * 2];
    assert!(matches!(
        encode_frame(&message, &mut buf),
        Err(FrameError::Oversize { .. })
    ));
}

#[test]
fn trailing_frames_are_left_for_the_caller() {
    let mut stream = encode_frame_to_vec(&ToGame::PanelOpen(PanelOpen(true))).unwrap();
    let first_len = stream.len();
    stream.extend(encode_frame_to_vec(&ToGame::PanelOpen(PanelOpen(false))).unwrap());
    let (first, used) = decode_frame::<ToGame>(&stream).unwrap();
    assert_eq!(used, first_len);
    assert_eq!(first, ToGame::PanelOpen(PanelOpen(true)));
    let (second, _) = decode_frame::<ToGame>(&stream[used..]).unwrap();
    assert_eq!(second, ToGame::PanelOpen(PanelOpen(false)));
}

#[test]
fn garbage_payload_is_malformed() {
    let mut frame = vec![2, 0, 0, 0, 0xff, 0xff];
    assert_eq!(decode_frame::<ToGame>(&frame), Err(FrameError::Malformed));
    frame = encode_frame_to_vec(&ToGame::PanelOpen(PanelOpen(true))).unwrap();
    frame.push(0);
    frame[0] += 1;
    assert_eq!(decode_frame::<ToGame>(&frame), Err(FrameError::Malformed));
}
