use std::sync::Arc;

use kindred_panel_wire::{
    FRAME_HEADER_BYTES, MAX_FRAME_PAYLOAD_BYTES, ToGame, ToOverlay, decode_frame,
    encode_frame_to_vec,
};

use super::{GameMessage, INITIAL_RECV_BUFFER_BYTES, RECV_GROW_ATTEMPTS};
use crate::{Exports, SendError, map_send_code};

const MAX_RECV_BUFFER_BYTES: usize = FRAME_HEADER_BYTES + MAX_FRAME_PAYLOAD_BYTES;

#[derive(Clone)]
pub struct Panel {
    exports: Arc<dyn Exports>,
    buffer: Vec<u8>,
}

impl Panel {
    pub(crate) fn new(exports: Arc<dyn Exports>) -> Self {
        Self {
            exports,
            buffer: vec![0; INITIAL_RECV_BUFFER_BYTES],
        }
    }

    pub fn send(&self, message: &ToOverlay<'_>) -> Result<(), SendError> {
        let frame = encode_frame_to_vec(message).map_err(SendError::Encode)?;
        map_send_code(self.exports.send(&frame))
    }

    pub fn recv(&mut self) -> Option<GameMessage> {
        self.recv_with(|message| GameMessage::from(message))
    }

    pub fn recv_with<R>(&mut self, read: impl FnOnce(ToGame<'_>) -> R) -> Option<R> {
        loop {
            let len = self.read_frame()?;
            if let Ok((message, _)) = decode_frame::<ToGame<'_>>(&self.buffer[..len]) {
                return Some(read(message));
            }
        }
    }

    pub fn buffer_bytes(&self) -> usize {
        self.buffer.len()
    }

    fn read_frame(&mut self) -> Option<usize> {
        for _ in 0..RECV_GROW_ATTEMPTS {
            let code = self.exports.recv(&mut self.buffer);
            if code == 0 || code == isize::MIN {
                return None;
            }
            if code > 0 {
                let len = code.unsigned_abs();
                return (len <= self.buffer.len()).then_some(len);
            }
            let needed = code.unsigned_abs();
            if needed > MAX_RECV_BUFFER_BYTES {
                return None;
            }
            self.buffer.resize(needed.max(self.buffer.len()), 0);
        }
        None
    }
}
