use serde::{Deserialize, Serialize};

use super::{ListEntries, Schema, Values};
use crate::Reply;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ToOverlay<'a> {
    #[serde(borrow)]
    Schema(Schema<'a>),
    #[serde(borrow)]
    Values(Values<'a>),
    #[serde(borrow)]
    ListEntries(ListEntries<'a>),
    #[serde(borrow)]
    Reply(Reply<'a>),
}
