use serde::Serialize;

use super::{FRAME_HEADER_BYTES, FrameError, MAX_FRAME_PAYLOAD_BYTES};

pub fn encode_frame<T: Serialize>(message: &T, buf: &mut [u8]) -> Result<usize, FrameError> {
    if buf.len() < FRAME_HEADER_BYTES {
        return Err(FrameError::BufferTooSmall);
    }
    let (header, payload_area) = buf.split_at_mut(FRAME_HEADER_BYTES);
    let capacity = payload_area.len().min(MAX_FRAME_PAYLOAD_BYTES);
    let payload = postcard::to_slice(message, &mut payload_area[..capacity]).map_err(|_| {
        if capacity == MAX_FRAME_PAYLOAD_BYTES {
            FrameError::Oversize {
                len: MAX_FRAME_PAYLOAD_BYTES + 1,
            }
        } else {
            FrameError::BufferTooSmall
        }
    })?;
    let len = payload.len();
    header.copy_from_slice(&(len as u32).to_le_bytes());
    Ok(FRAME_HEADER_BYTES + len)
}

#[cfg(feature = "alloc")]
pub fn encode_frame_to_vec<T: Serialize>(message: &T) -> Result<alloc::vec::Vec<u8>, FrameError> {
    let payload = postcard::to_allocvec(message).map_err(|_| FrameError::Malformed)?;
    if payload.len() > MAX_FRAME_PAYLOAD_BYTES {
        return Err(FrameError::Oversize { len: payload.len() });
    }
    let mut frame = alloc::vec::Vec::with_capacity(FRAME_HEADER_BYTES + payload.len());
    frame.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    frame.extend_from_slice(&payload);
    Ok(frame)
}
