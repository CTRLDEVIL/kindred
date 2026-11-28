use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ListEntries<'a> {
    pub item_id: u32,
    #[serde(borrow)]
    pub entries: Vec<(u32, &'a str)>,
}
