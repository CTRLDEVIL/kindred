use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::Value;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Values<'a>(#[serde(borrow)] pub Vec<(u32, Value<'a>)>);
