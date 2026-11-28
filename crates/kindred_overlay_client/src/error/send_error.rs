use std::fmt;

use kindred_panel_wire::FrameError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SendError {
    Encode(FrameError),
    BadPointer,
    Overflow,
    Malformed,
    Unknown(i32),
}

impl fmt::Display for SendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Encode(error) => write!(f, "could not encode the frame: {error}"),
            Self::BadPointer => f.write_str("the overlay rejected the frame pointer"),
            Self::Overflow => f.write_str("the overlay queue is full"),
            Self::Malformed => f.write_str("the overlay rejected the frame as malformed"),
            Self::Unknown(code) => write!(f, "the overlay send returned {code}"),
        }
    }
}

impl std::error::Error for SendError {}
