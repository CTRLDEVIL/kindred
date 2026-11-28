use std::sync::OnceLock;

use crate::diagnostics::log_line;
use crate::panels::PanelHub;

static GLOBAL_HUB: OnceLock<PanelHub> = OnceLock::new();

pub fn panel_hub() -> &'static PanelHub {
    GLOBAL_HUB.get_or_init(|| PanelHub::with_logger(log_line))
}
