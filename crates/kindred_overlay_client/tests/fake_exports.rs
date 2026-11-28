use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use kindred_overlay_client::Exports;

pub const NO_START_CODE: i32 = 0;

#[derive(Default)]
pub struct FakeExports {
    pub start_code: i32,
    pub send_code: i32,
    pub started_with: Mutex<Vec<Vec<u8>>>,
    pub sent: Mutex<Vec<Vec<u8>>>,
    pub incoming: Mutex<VecDeque<Vec<u8>>>,
    pub recv_capacities: Mutex<Vec<usize>>,
}

impl FakeExports {
    pub fn shared() -> Arc<Self> {
        Arc::new(Self {
            start_code: NO_START_CODE,
            ..Self::default()
        })
    }

    pub fn queue(&self, frame: Vec<u8>) {
        self.incoming.lock().unwrap().push_back(frame);
    }
}

impl Exports for FakeExports {
    fn start(&self, config: &[u8]) -> i32 {
        self.started_with.lock().unwrap().push(config.to_vec());
        self.start_code
    }

    fn send(&self, frames: &[u8]) -> i32 {
        self.sent.lock().unwrap().push(frames.to_vec());
        self.send_code
    }

    fn recv(&self, buf: &mut [u8]) -> isize {
        self.recv_capacities.lock().unwrap().push(buf.len());
        let mut incoming = self.incoming.lock().unwrap();
        let Some(frame) = incoming.front() else {
            return 0;
        };
        if frame.len() > buf.len() {
            return -(frame.len() as isize);
        }
        buf[..frame.len()].copy_from_slice(frame);
        let len = frame.len() as isize;
        incoming.pop_front();
        len
    }
}
