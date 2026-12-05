use crate::transport::{MAX_PAYLOAD_BYTES, NetError};

pub const FRAGMENT_HEADER_BYTES: usize = 4;
pub const FRAGMENT_DATA_BYTES: usize = MAX_PAYLOAD_BYTES - FRAGMENT_HEADER_BYTES;
pub const MAX_DATAGRAM_BYTES: usize = 1500;
pub const MAX_FRAGMENTS: usize = MAX_DATAGRAM_BYTES.div_ceil(FRAGMENT_DATA_BYTES);

pub(super) struct Fragment<'a> {
    pub(super) id: u16,
    pub(super) index: u8,
    pub(super) count: u8,
    pub(super) data: &'a [u8],
}

pub(super) fn split(id: u16, payload: &[u8]) -> Result<Vec<Vec<u8>>, NetError> {
    if payload.len() > MAX_DATAGRAM_BYTES {
        return Err(NetError::PayloadTooLarge {
            len: payload.len(),
            limit: MAX_DATAGRAM_BYTES,
        });
    }
    let chunks: Vec<&[u8]> = if payload.is_empty() {
        vec![payload]
    } else {
        payload.chunks(FRAGMENT_DATA_BYTES).collect()
    };
    // MAX_FRAGMENTS is 3, so the counts always fit the header's u8 fields.
    let count = chunks.len() as u8;
    Ok(chunks
        .into_iter()
        .enumerate()
        .map(|(index, data)| {
            let mut frame = Vec::with_capacity(FRAGMENT_HEADER_BYTES + data.len());
            frame.extend_from_slice(&id.to_be_bytes());
            frame.push(index as u8);
            frame.push(count);
            frame.extend_from_slice(data);
            frame
        })
        .collect())
}

pub(super) fn parse(frame: &[u8]) -> Option<Fragment<'_>> {
    let (header, data) = frame.split_at_checked(FRAGMENT_HEADER_BYTES)?;
    let fragment = Fragment {
        id: u16::from_be_bytes([header[0], header[1]]),
        index: header[2],
        count: header[3],
        data,
    };
    let sane = fragment.count >= 1
        && usize::from(fragment.count) <= MAX_FRAGMENTS
        && fragment.index < fragment.count
        && data.len() <= FRAGMENT_DATA_BYTES;
    sane.then_some(fragment)
}
