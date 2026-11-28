use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reply<'a> {
    pub request_id: u32,
    pub ok: bool,
    #[serde(borrow)]
    pub message: &'a str,
}
