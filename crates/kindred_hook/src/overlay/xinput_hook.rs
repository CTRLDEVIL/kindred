use core::ffi::c_void;
use std::sync::atomic::{AtomicPtr, Ordering};

use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};

use crate::detour::hook_address;
use crate::diagnostics::log_line;
use crate::overlay_input::{XINPUT_ERROR_SUCCESS, XinputState, neutralize, xinput_is_muted};

const XINPUT_ERROR_DEVICE_NOT_CONNECTED: u32 = 1167;

static ORIGINAL_GET_STATE: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());

type GetStateFn = extern "system" fn(u32, *mut XinputState) -> u32;

#[expect(
    unsafe_code,
    reason = "hooks XInputGetState in the already loaded xinput module"
)]
pub(super) fn install_when_loaded() {
    let candidates = [
        ("xinput1_4", windows_sys::w!("xinput1_4.dll")),
        ("xinput1_3", windows_sys::w!("xinput1_3.dll")),
    ];
    for (label, module_name) in candidates {
        // SAFETY: `module_name` is a static NUL-terminated UTF-16 string.
        let module = unsafe { GetModuleHandleW(module_name) };
        if module.is_null() {
            continue;
        }
        // SAFETY: `module` is a live module handle and the name is NUL-terminated.
        let Some(target) = (unsafe { GetProcAddress(module, c"XInputGetState".as_ptr().cast()) })
        else {
            log_line(&format!("xinput: {label} has no XInputGetState"));
            return;
        };
        log_line(&format!("xinput: muting through {label}"));
        let replacement = detour_get_state as GetStateFn as *mut c_void;
        // SAFETY: `target` is XInputGetState and the replacement has its signature.
        unsafe {
            hook_address(
                "XInputGetState",
                target as usize,
                replacement,
                &ORIGINAL_GET_STATE,
            )
        };
        return;
    }
    log_line("xinput: neither xinput1_4 nor xinput1_3 is loaded, no mute");
}

#[expect(
    unsafe_code,
    reason = "calls the original XInputGetState and edits the caller's state"
)]
extern "system" fn detour_get_state(user_index: u32, state: *mut XinputState) -> u32 {
    let original = ORIGINAL_GET_STATE.load(Ordering::Acquire);
    if original.is_null() {
        return XINPUT_ERROR_DEVICE_NOT_CONNECTED;
    }
    // SAFETY: the trampoline stored by `hook_address` has XInputGetState's signature.
    let original = unsafe { core::mem::transmute::<*mut c_void, GetStateFn>(original) };
    let result = original(user_index, state);
    if result == XINPUT_ERROR_SUCCESS && xinput_is_muted() && !state.is_null() {
        // SAFETY: the game passed a writable XINPUT_STATE that the original just filled.
        neutralize(unsafe { &mut *state });
    }
    result
}
