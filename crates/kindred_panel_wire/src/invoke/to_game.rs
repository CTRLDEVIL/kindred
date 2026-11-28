use serde::{Deserialize, Serialize};

use crate::{Hello, Invoke, PanelOpen};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum ToGame<'a> {
    Hello(Hello),
    #[serde(borrow)]
    Invoke(Invoke<'a>),
    PanelOpen(PanelOpen),
}
