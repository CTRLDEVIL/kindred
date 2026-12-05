#![cfg(windows)]
#![expect(
    unsafe_code,
    reason = "the test hooks and calls raw function addresses"
)]

use core::ffi::c_void;
use core::hint::black_box;
use core::sync::atomic::{AtomicU32, Ordering};

use kindred_hook::detour::Detour;

static REPLACEMENT_CALLS: AtomicU32 = AtomicU32::new(0);

#[inline(never)]
extern "C" fn add_ten(value: u32) -> u32 {
    let mut total = black_box(value);
    for step in 0..black_box(10_u32) {
        total = black_box(total + 1 + step - step);
    }
    total
}

extern "C" fn add_hundred(value: u32) -> u32 {
    REPLACEMENT_CALLS.fetch_add(1, Ordering::SeqCst);
    black_box(value) + 100
}

#[test]
fn a_detour_redirects_a_function_of_the_running_process() {
    let target: extern "C" fn(u32) -> u32 = black_box(add_ten);
    assert_eq!(target(1), 11, "the function works before it is hooked");
    assert_eq!(REPLACEMENT_CALLS.load(Ordering::SeqCst), 0);

    // SAFETY: both functions are `extern "C" fn(u32) -> u32`, and the hook is removed before the test ends.
    let detour = unsafe {
        Detour::create_at_address(target as usize, add_hundred as *mut c_void).expect("create")
    };
    detour.enable().expect("enable");

    assert_eq!(target(1), 101, "the call goes to the replacement");
    assert_eq!(REPLACEMENT_CALLS.load(Ordering::SeqCst), 1);

    // SAFETY: the trampoline runs the original function, whose signature is the one hooked.
    let original: extern "C" fn(u32) -> u32 = unsafe { core::mem::transmute(detour.trampoline()) };
    assert_eq!(original(1), 11, "the trampoline still reaches the original");

    detour.uninstall().expect("uninstall");
    assert_eq!(target(1), 11, "the original is restored");
}
