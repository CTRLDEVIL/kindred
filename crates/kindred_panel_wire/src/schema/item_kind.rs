use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ItemKind<'a> {
    Heading,
    Button,
    Toggle(bool),
    Slider {
        min: f32,
        max: f32,
        step: f32,
    },
    Choice {
        #[serde(borrow)]
        options: Vec<&'a str>,
    },
    List {
        searchable: bool,
    },
    Text {
        max_len: u32,
    },
    Readout,
    Separator,
}
