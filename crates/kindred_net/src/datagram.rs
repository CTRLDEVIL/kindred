mod fragment;
mod reassembly;
mod transport;

use std::time::Duration;

pub use fragment::{FRAGMENT_DATA_BYTES, FRAGMENT_HEADER_BYTES, MAX_DATAGRAM_BYTES, MAX_FRAGMENTS};
pub use reassembly::Reassembler;
pub use transport::FragmentingTransport;

pub const REASSEMBLY_TIMEOUT: Duration = Duration::from_millis(500);
pub const MAX_PENDING_DATAGRAMS: usize = 16;
