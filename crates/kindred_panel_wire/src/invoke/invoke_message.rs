use serde::{Deserialize, Serialize};

use crate::Value;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Invoke<'a> {
    pub request_id: u32,
    pub item_id: u32,
    #[serde(borrow)]
    pub value: Value<'a>,
}
