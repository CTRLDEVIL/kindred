use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Value<'a> {
    Unit,
    Bool(bool),
    Number(f32),
    Index(u32),
    #[serde(borrow)]
    Text(&'a str),
}
