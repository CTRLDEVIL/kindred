use crate::{GameMessage, WireError, decode, decode_ignoring_trailing, encode};

pub const ENVELOPE_BYTES: usize = 2;
pub const MAX_ENVELOPE_BYTES: usize = 4;
pub const ADDRESSED_TO_BITMASK: u8 = 0xFE;
pub const ADDRESSED_TO_EVERYONE: u8 = 0xFF;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Everyone,
    Slot(u8),
    Slots(u16),
}

/// Who a frame after the handshake is from, and which players it is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Envelope {
    pub from: u8,
    pub to: Target,
}

impl Envelope {
    pub const fn wire_len(&self) -> usize {
        match self.to {
            Target::Slots(_) => MAX_ENVELOPE_BYTES,
            Target::Everyone | Target::Slot(_) => ENVELOPE_BYTES,
        }
    }
}

/// Writes `[from, to]` (or `[from, 0xFE, mask_lo, mask_hi]`) in front of the encoded message.
pub fn encode_enveloped<M: GameMessage>(
    envelope: &Envelope,
    message: &M,
) -> Result<Vec<u8>, WireError> {
    frame_enveloped(envelope, &encode(message)?)
}

/// Writes `[from, to]` (or `[from, 0xFE, mask_lo, mask_hi]`) in front of `body`, which is sent as it is.
pub fn frame_enveloped(envelope: &Envelope, body: &[u8]) -> Result<Vec<u8>, WireError> {
    if envelope.from == ADDRESSED_TO_EVERYONE {
        return Err(WireError::OutOfRange { field: "from" });
    }
    let mut frame = Vec::with_capacity(envelope.wire_len() + body.len());
    frame.push(envelope.from);
    match envelope.to {
        Target::Everyone => frame.push(ADDRESSED_TO_EVERYONE),
        Target::Slot(ADDRESSED_TO_EVERYONE | ADDRESSED_TO_BITMASK) => {
            return Err(WireError::OutOfRange { field: "to" });
        }
        Target::Slot(slot) => frame.push(slot),
        Target::Slots(0) => return Err(WireError::OutOfRange { field: "to" }),
        Target::Slots(mask) => {
            frame.push(ADDRESSED_TO_BITMASK);
            frame.extend_from_slice(&mask.to_le_bytes());
        }
    }
    frame.extend_from_slice(body);
    Ok(frame)
}

/// Reads a frame written by [`encode_enveloped`]; the body keeps every limit of [`decode`].
pub fn decode_enveloped<M: GameMessage>(frame: &[u8]) -> Result<(Envelope, M), WireError> {
    let (envelope, body) = split_envelope(frame)?;
    Ok((envelope, decode(body)?))
}

/// Like [`decode_enveloped`], but bytes after the message are counted, not refused.
pub fn decode_enveloped_ignoring_trailing<M: GameMessage>(
    frame: &[u8],
) -> Result<(Envelope, M, usize), WireError> {
    let (envelope, body) = split_envelope(frame)?;
    let (message, extra) = decode_ignoring_trailing(body)?;
    Ok((envelope, message, extra))
}

fn split_envelope(frame: &[u8]) -> Result<(Envelope, &[u8]), WireError> {
    if frame.is_empty() {
        return Err(WireError::Empty);
    }
    let [from, to, rest @ ..] = frame else {
        return Err(WireError::Truncated);
    };
    if *from == ADDRESSED_TO_EVERYONE {
        return Err(WireError::OutOfRange { field: "from" });
    }
    match *to {
        ADDRESSED_TO_EVERYONE => Ok((
            Envelope {
                from: *from,
                to: Target::Everyone,
            },
            rest,
        )),
        ADDRESSED_TO_BITMASK => {
            let [lo, hi, body @ ..] = rest else {
                return Err(WireError::Truncated);
            };
            let mask = u16::from_le_bytes([*lo, *hi]);
            if mask == 0 {
                return Err(WireError::OutOfRange { field: "to" });
            }
            Ok((
                Envelope {
                    from: *from,
                    to: Target::Slots(mask),
                },
                body,
            ))
        }
        slot => Ok((
            Envelope {
                from: *from,
                to: Target::Slot(slot),
            },
            rest,
        )),
    }
}
