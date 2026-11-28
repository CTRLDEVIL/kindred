use std::path::Path;
use std::sync::Arc;

use super::Overlay;
use crate::{Exports, OverlayConfig, StartError, map_start_code};

pub fn start_with(
    exports: Arc<dyn Exports>,
    config: &OverlayConfig,
) -> Result<Overlay, StartError> {
    map_start_code(exports.start(config.render().as_bytes()))?;
    Ok(Overlay::new(exports))
}

#[cfg(windows)]
pub fn start(dll_path: &Path, config: &OverlayConfig) -> Result<Overlay, StartError> {
    let exports = crate::exports::DllExports::load(dll_path)?;
    start_with(Arc::new(exports), config)
}

#[cfg(not(windows))]
pub fn start(_dll_path: &Path, _config: &OverlayConfig) -> Result<Overlay, StartError> {
    Err(StartError::Unsupported)
}
