#![no_std]

#[cfg(feature = "alloc")]
extern crate alloc;

mod frame;
mod hello;
mod invoke;
mod reply;
mod value;

#[cfg(feature = "alloc")]
mod schema;

pub use frame::{
    FRAME_HEADER_BYTES, FrameError, MAX_FRAME_PAYLOAD_BYTES, decode_frame, encode_frame,
    peek_frame_len,
};
pub use hello::{Hello, PROTOCOL_VERSION};
pub use invoke::{Invoke, PanelOpen, ToGame};
pub use reply::Reply;
pub use value::Value;

#[cfg(feature = "alloc")]
pub use frame::encode_frame_to_vec;
#[cfg(feature = "alloc")]
pub use schema::{Item, ItemKind, ListEntries, Page, Schema, ToOverlay, Values};
