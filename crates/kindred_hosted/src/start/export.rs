use std::panic;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use kindred_hook::diagnostics::{LogSettings, configure, log_line};
use kindred_hook::hosted_config::HostedSettings;
use kindred_hook::overlay::install_hosted;

use crate::demo_game::DemoGame;

const START_OK: i32 = 0;
const START_ALREADY_RUNNING: i32 = 1;
const START_BAD_POINTER: i32 = -1;
const START_BAD_CONFIG: i32 = -2;
const START_THREAD_FAILED: i32 = -3;
const DEFAULT_LOG_PATH: &str = "kindred_hosted.log";
const HOSTED_BUILD_LABEL: &str = "hosted";

kindred_hook::embed_hook_marker!("hosted", "hosted");

static STARTED: AtomicBool = AtomicBool::new(false);
static LOG_PATH: OnceLock<String> = OnceLock::new();

fn resolve_log_path() -> String {
    LOG_PATH
        .get()
        .cloned()
        .unwrap_or_else(|| DEFAULT_LOG_PATH.to_owned())
}

#[expect(
    unsafe_code,
    reason = "a host calls this export through a raw pointer and length"
)]
#[unsafe(no_mangle)]
pub extern "C" fn kindred_hook_start(config_ptr: *const u8, len: usize) -> i32 {
    let bytes: &[u8] = if len == 0 {
        &[]
    } else if config_ptr.is_null() {
        return START_BAD_POINTER;
    } else {
        // SAFETY: the host promises `config_ptr` points at `len` readable bytes for this call.
        unsafe { core::slice::from_raw_parts(config_ptr, len) }
    };
    let settings = match HostedSettings::parse(bytes) {
        Ok(settings) => settings,
        Err(_) => return START_BAD_CONFIG,
    };
    if STARTED.swap(true, Ordering::SeqCst) {
        return START_ALREADY_RUNNING;
    }
    if let Some(path) = settings.log_path.clone() {
        let _ = LOG_PATH.set(path);
    }
    configure(LogSettings {
        build_commit: HOSTED_BUILD_LABEL,
        resolve_path: resolve_log_path,
    });
    let spawned = std::thread::Builder::new()
        .name("kindred-hosted-install".to_owned())
        .spawn(move || {
            log_line(&format!(
                "hosted start: renderer {:?}, hotkey {}, mute_xinput {}",
                settings.renderer,
                settings.input.hotkey.name(),
                settings.input.mute_xinput
            ));
            let result = panic::catch_unwind(|| {
                install_hosted(settings.renderer, None, settings.input, DemoGame::new);
            });
            if result.is_err() {
                log_line("hosted start: install panicked");
            }
        });
    match spawned {
        Ok(_) => START_OK,
        Err(_) => START_THREAD_FAILED,
    }
}
