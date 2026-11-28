use serde::{Deserialize, Serialize};

use super::ItemKind;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Item<'a> {
    pub id: u32,
    #[serde(borrow)]
    pub label: &'a str,
    #[serde(borrow)]
    pub kind: ItemKind<'a>,
}
