use kindred_wire::{
    ADDRESSED_TO_BITMASK, ADDRESSED_TO_EVERYONE, ENVELOPE_BYTES, Envelope, MAX_ENVELOPE_BYTES,
    MAX_FRAME_BYTES, MAX_MESSAGE_BYTES, Target, WireError, decode_enveloped,
    decode_enveloped_ignoring_trailing, encode, encode_enveloped, frame_enveloped,
};

use crate::tiny::Tiny;

#[test]
fn an_enveloped_message_round_trips() {
    let envelope = Envelope {
        from: 1,
        to: Target::Slot(0),
    };
    let message = Tiny::Blob(vec![4, 5]);
    let frame = encode_enveloped(&envelope, &message).expect("encodes");
    assert_eq!(decode_enveloped::<Tiny>(&frame), Ok((envelope, message)));
    assert_eq!(envelope.wire_len(), ENVELOPE_BYTES);
}

#[test]
fn the_envelope_is_from_then_to_in_front_of_the_body() {
    let message = Tiny::Blob(vec![7]);
    let body = encode(&message).expect("encodes");
    let frame = encode_enveloped(
        &Envelope {
            from: 0,
            to: Target::Slot(1),
        },
        &message,
    )
    .expect("encodes");
    assert_eq!(frame[..ENVELOPE_BYTES], [0, 1]);
    assert_eq!(frame[ENVELOPE_BYTES..], body[..]);
}

#[test]
fn a_frame_for_everyone_is_addressed_to_0xff() {
    let envelope = Envelope {
        from: 1,
        to: Target::Everyone,
    };
    let frame = encode_enveloped(&envelope, &Tiny::Blob(vec![])).expect("encodes");
    assert_eq!(frame[1], 0xFF);
    assert_eq!(frame[1], ADDRESSED_TO_EVERYONE);
    let (decoded, _) = decode_enveloped::<Tiny>(&frame).expect("decodes");
    assert_eq!(decoded, envelope);
    assert_eq!(envelope.wire_len(), ENVELOPE_BYTES);
}

#[test]
fn single_slot_targets_zero_through_fifteen_round_trip_as_two_bytes() {
    let message = Tiny::Blob(vec![3]);
    let body = encode(&message).expect("encodes");
    for slot in 0..=15u8 {
        let envelope = Envelope {
            from: 2,
            to: Target::Slot(slot),
        };
        let frame = encode_enveloped(&envelope, &message).expect("encodes");
        assert_eq!(frame.len(), ENVELOPE_BYTES + body.len());
        assert_eq!(frame[..ENVELOPE_BYTES], [2, slot]);
        assert_eq!(decode_enveloped::<Tiny>(&frame), Ok((envelope, message.clone())));
    }
}

#[test]
fn bitmask_frames_round_trip_as_four_bytes_little_endian() {
    let message = Tiny::Blob(vec![4, 5]);
    let body = encode(&message).expect("encodes");
    for mask in [0x0001u16, 0x0003, 0x00FF, 0x8001, 0xABCD, 0xFFFF] {
        let envelope = Envelope {
            from: 3,
            to: Target::Slots(mask),
        };
        assert_eq!(envelope.wire_len(), MAX_ENVELOPE_BYTES);
        let frame = encode_enveloped(&envelope, &message).expect("encodes");
        assert_eq!(frame.len(), MAX_ENVELOPE_BYTES + body.len());
        let [lo, hi] = mask.to_le_bytes();
        assert_eq!(frame[..MAX_ENVELOPE_BYTES], [3, ADDRESSED_TO_BITMASK, lo, hi]);
        assert_eq!(frame[MAX_ENVELOPE_BYTES..], body[..]);
        assert_eq!(decode_enveloped::<Tiny>(&frame), Ok((envelope, message.clone())));
    }
}

#[test]
fn the_everyone_and_bitmask_markers_are_not_player_slots() {
    let to_everyone_by_slot = Envelope {
        from: 0,
        to: Target::Slot(ADDRESSED_TO_EVERYONE),
    };
    assert_eq!(
        encode_enveloped(&to_everyone_by_slot, &Tiny::Blob(vec![])),
        Err(WireError::OutOfRange { field: "to" })
    );
    let to_bitmask_by_slot = Envelope {
        from: 0,
        to: Target::Slot(ADDRESSED_TO_BITMASK),
    };
    assert_eq!(
        encode_enveloped(&to_bitmask_by_slot, &Tiny::Blob(vec![])),
        Err(WireError::OutOfRange { field: "to" })
    );
    let from_everyone = Envelope {
        from: ADDRESSED_TO_EVERYONE,
        to: Target::Everyone,
    };
    assert_eq!(
        encode_enveloped(&from_everyone, &Tiny::Blob(vec![])),
        Err(WireError::OutOfRange { field: "from" })
    );
    let body = encode(&Tiny::Blob(vec![])).expect("encodes");
    let frame = [&[ADDRESSED_TO_EVERYONE, 0][..], &body].concat();
    assert_eq!(
        decode_enveloped::<Tiny>(&frame),
        Err(WireError::OutOfRange { field: "from" })
    );
    let bitmask_from_everyone = [&[ADDRESSED_TO_EVERYONE, ADDRESSED_TO_BITMASK, 0x03, 0x00][..], &body].concat();
    assert_eq!(
        decode_enveloped::<Tiny>(&bitmask_from_everyone),
        Err(WireError::OutOfRange { field: "from" })
    );
    assert_eq!(
        encode_enveloped(
            &Envelope {
                from: 1,
                to: Target::Slots(0),
            },
            &Tiny::Blob(vec![]),
        ),
        Err(WireError::OutOfRange { field: "to" })
    );
    let empty_mask = [&[1, ADDRESSED_TO_BITMASK, 0x00, 0x00][..], &body].concat();
    assert_eq!(
        decode_enveloped::<Tiny>(&empty_mask),
        Err(WireError::OutOfRange { field: "to" })
    );
}

#[test]
fn a_frame_shorter_than_the_envelope_is_truncated() {
    assert_eq!(decode_enveloped::<Tiny>(&[]), Err(WireError::Empty));
    assert_eq!(decode_enveloped::<Tiny>(&[0]), Err(WireError::Truncated));
    assert_eq!(decode_enveloped::<Tiny>(&[0, 1]), Err(WireError::Empty));
    assert_eq!(
        decode_enveloped::<Tiny>(&[0, ADDRESSED_TO_BITMASK]),
        Err(WireError::Truncated)
    );
    assert_eq!(
        decode_enveloped::<Tiny>(&[0, ADDRESSED_TO_BITMASK, 0x03]),
        Err(WireError::Truncated)
    );
    assert_eq!(
        decode_enveloped::<Tiny>(&[0, ADDRESSED_TO_BITMASK, 0x03, 0x00]),
        Err(WireError::Empty)
    );
}

#[test]
fn the_body_limit_is_still_the_message_limit() {
    assert_eq!(MAX_MESSAGE_BYTES, 512);
    assert_eq!(ENVELOPE_BYTES, 2);
    assert_eq!(MAX_ENVELOPE_BYTES, 4);
    assert_eq!(MAX_FRAME_BYTES, 516);
    assert_eq!(MAX_FRAME_BYTES, MAX_MESSAGE_BYTES + MAX_ENVELOPE_BYTES);
    let largest = Tiny::Blob(vec![0; MAX_MESSAGE_BYTES - 3]);
    let everyone = Envelope {
        from: 0,
        to: Target::Everyone,
    };
    let two_byte_frame = encode_enveloped(&everyone, &largest).expect("encodes");
    assert_eq!(two_byte_frame.len(), MAX_MESSAGE_BYTES + ENVELOPE_BYTES);
    assert_eq!(
        decode_enveloped::<Tiny>(&two_byte_frame),
        Ok((everyone, largest.clone()))
    );
    let bitmask = Envelope {
        from: 0,
        to: Target::Slots(0x00FF),
    };
    let frame = encode_enveloped(&bitmask, &largest).expect("encodes");
    assert_eq!(frame.len(), MAX_FRAME_BYTES);
    assert_eq!(decode_enveloped::<Tiny>(&frame), Ok((bitmask, largest)));
    let oversize = Tiny::Blob(vec![0; MAX_MESSAGE_BYTES]);
    assert!(matches!(
        encode_enveloped(&bitmask, &oversize),
        Err(WireError::TooLarge {
            limit: MAX_MESSAGE_BYTES,
            ..
        })
    ));
    let mut too_long = frame;
    too_long.push(0);
    assert!(matches!(
        decode_enveloped::<Tiny>(&too_long),
        Err(WireError::TooLarge {
            limit: MAX_MESSAGE_BYTES,
            ..
        })
    ));
}

#[test]
fn a_frame_with_bytes_after_the_message_is_read_with_the_extra_counted() {
    let envelope = Envelope {
        from: 1,
        to: Target::Slot(0),
    };
    let message = Tiny::Blob(vec![4, 5]);
    let mut frame = encode_enveloped(&envelope, &message).expect("encodes");
    frame.extend_from_slice(&[9, 9]);
    assert_eq!(
        decode_enveloped::<Tiny>(&frame),
        Err(WireError::TrailingBytes { extra: 2 })
    );
    assert_eq!(
        decode_enveloped_ignoring_trailing::<Tiny>(&frame),
        Ok((envelope, message.clone(), 2))
    );

    let bitmask = Envelope {
        from: 2,
        to: Target::Slots(0x003A),
    };
    let mut masked_frame = encode_enveloped(&bitmask, &message).expect("encodes");
    masked_frame.extend_from_slice(&[0xAA, 0xBB, 0xCC]);
    assert_eq!(
        decode_enveloped_ignoring_trailing::<Tiny>(&masked_frame),
        Ok((bitmask, message, 3))
    );
    assert_eq!(
        &masked_frame[bitmask.wire_len()..masked_frame.len() - 3],
        encode(&Tiny::Blob(vec![4, 5])).expect("encodes").as_slice()
    );
}

#[test]
fn an_exact_frame_has_no_extra_bytes_when_read_ignoring_trailing() {
    let envelope = Envelope {
        from: 2,
        to: Target::Everyone,
    };
    let message = Tiny::Blob(vec![1]);
    let frame = encode_enveloped(&envelope, &message).expect("encodes");
    assert_eq!(
        decode_enveloped_ignoring_trailing::<Tiny>(&frame),
        Ok((envelope, message, 0))
    );
}

#[test]
fn reading_ignoring_trailing_still_refuses_a_truncated_or_invalid_message() {
    assert_eq!(
        decode_enveloped_ignoring_trailing::<Tiny>(&[]),
        Err(WireError::Empty)
    );
    assert_eq!(
        decode_enveloped_ignoring_trailing::<Tiny>(&[1, 0xFF]),
        Err(WireError::Empty)
    );
    assert_eq!(
        decode_enveloped_ignoring_trailing::<Tiny>(&[1, ADDRESSED_TO_BITMASK, 0x03]),
        Err(WireError::Truncated)
    );
    let forbidden = postcard::to_stdvec(&Tiny::Forbidden).expect("serializes");
    let frame = frame_enveloped(
        &Envelope {
            from: 1,
            to: Target::Everyone,
        },
        &forbidden,
    )
    .expect("frames");
    assert!(decode_enveloped_ignoring_trailing::<Tiny>(&frame).is_err());
}

#[test]
fn a_framed_body_is_written_as_given() {
    let body = [7, 8, 9];
    let frame = frame_enveloped(
        &Envelope {
            from: 1,
            to: Target::Slot(0),
        },
        &body,
    )
    .expect("frames");
    assert_eq!(frame, vec![1, 0, 7, 8, 9]);
    let masked = frame_enveloped(
        &Envelope {
            from: 1,
            to: Target::Slots(0x0102),
        },
        &body,
    )
    .expect("frames");
    assert_eq!(masked, vec![1, ADDRESSED_TO_BITMASK, 0x02, 0x01, 7, 8, 9]);
    assert_eq!(
        frame_enveloped(
            &Envelope {
                from: 0xFF,
                to: Target::Everyone,
            },
            &body
        ),
        Err(WireError::OutOfRange { field: "from" })
    );
}
