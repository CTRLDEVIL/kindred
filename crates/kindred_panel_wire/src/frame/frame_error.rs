use core::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameError {
    Incomplete,
    Oversize { len: usize },
    BufferTooSmall,
    Malformed,
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Incomplete => f.write_str("frame is incomplete"),
            Self::Oversize { len } => write!(f, "frame payload of {len} bytes is too large"),
            Self::BufferTooSmall => f.write_str("buffer is too small for the frame"),
            Self::Malformed => f.write_str("frame payload is malformed"),
        }
    }
}

impl core::error::Error for FrameError {}
