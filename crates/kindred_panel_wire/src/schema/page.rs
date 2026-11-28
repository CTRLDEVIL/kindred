use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use super::Item;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Page<'a> {
    pub id: u32,
    #[serde(borrow)]
    pub title: &'a str,
    #[serde(borrow)]
    pub items: Vec<Item<'a>>,
}
