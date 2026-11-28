use serde::Deserialize;

use super::{FRAME_HEADER_BYTES, FrameError, MAX_FRAME_PAYLOAD_BYTES};

pub fn peek_frame_len(buf: &[u8]) -> Result<usize, FrameError> {
    let header: [u8; FRAME_HEADER_BYTES] = buf
        .get(..FRAME_HEADER_BYTES)
        .and_then(|bytes| bytes.try_into().ok())
        .ok_or(FrameError::Incomplete)?;
    let len = u32::from_le_bytes(header) as usize;
    if len > MAX_FRAME_PAYLOAD_BYTES {
        return Err(FrameError::Oversize { len });
    }
    Ok(FRAME_HEADER_BYTES + len)
}

pub fn decode_frame<'a, T: Deserialize<'a>>(buf: &'a [u8]) -> Result<(T, usize), FrameError> {
    let total = peek_frame_len(buf)?;
    let payload = buf
        .get(FRAME_HEADER_BYTES..total)
        .ok_or(FrameError::Incomplete)?;
    let (message, rest) =
        postcard::take_from_bytes::<T>(payload).map_err(|_| FrameError::Malformed)?;
    if !rest.is_empty() {
        return Err(FrameError::Malformed);
    }
    Ok((message, total))
}
