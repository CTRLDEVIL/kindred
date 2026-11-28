use std::sync::Arc;

use crate::{Exports, Panel};

#[derive(Clone)]
pub struct Overlay {
    exports: Arc<dyn Exports>,
}

impl Overlay {
    pub(super) fn new(exports: Arc<dyn Exports>) -> Self {
        Self { exports }
    }

    pub fn panel(&self) -> Panel {
        Panel::new(Arc::clone(&self.exports))
    }
}
