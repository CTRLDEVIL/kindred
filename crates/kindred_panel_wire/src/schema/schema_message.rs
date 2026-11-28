use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use super::Page;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Schema<'a> {
    pub protocol: u16,
    pub revision: u32,
    #[serde(borrow)]
    pub pages: Vec<Page<'a>>,
}
