use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use windows_sys::Win32::Foundation::GetLastError;
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

use super::Exports;
use crate::StartError;

const START_EXPORT: &str = "kindred_hook_start";
const SEND_EXPORT: &str = "kindred_panel_send";
const RECV_EXPORT: &str = "kindred_panel_recv";

type RawExport = unsafe extern "system" fn() -> isize;
type StartFn = unsafe extern "C" fn(*const u8, usize) -> i32;
type SendFn = unsafe extern "C" fn(*const u8, usize) -> i32;
type RecvFn = unsafe extern "C" fn(*mut u8, usize) -> isize;

pub struct DllExports {
    start: StartFn,
    send: SendFn,
    recv: RecvFn,
}

impl DllExports {
    #[expect(
        unsafe_code,
        reason = "loading a DLL and casting its exports to the C ABI signatures is unsafe"
    )]
    pub fn load(dll_path: &Path) -> Result<Self, StartError> {
        let wide: Vec<u16> = OsStr::new(dll_path).encode_wide().chain(Some(0)).collect();
        // SAFETY: `wide` is a NUL-terminated UTF-16 path that outlives the call.
        let module = unsafe { LoadLibraryW(wide.as_ptr()) };
        if module.is_null() {
            return Err(StartError::LoadFailed {
                path: dll_path.display().to_string(),
                // SAFETY: reads the calling thread's last error, no pointers involved.
                code: unsafe { GetLastError() },
            });
        }
        let resolve = |name: &'static str| {
            let c_name = format!("{name}\0");
            // SAFETY: `module` is a live module handle and `c_name` is NUL-terminated.
            unsafe { GetProcAddress(module, c_name.as_ptr()) }
                .ok_or(StartError::ExportMissing(name))
        };
        let start = resolve(START_EXPORT)?;
        let send = resolve(SEND_EXPORT)?;
        let recv = resolve(RECV_EXPORT)?;
        // SAFETY: the DLL documents these exports with exactly these C signatures, and the
        // module is never unloaded so the pointers stay valid.
        unsafe {
            Ok(Self {
                start: std::mem::transmute::<RawExport, StartFn>(start),
                send: std::mem::transmute::<RawExport, SendFn>(send),
                recv: std::mem::transmute::<RawExport, RecvFn>(recv),
            })
        }
    }
}

impl Exports for DllExports {
    #[expect(unsafe_code, reason = "calls a C export with a pointer and length")]
    fn start(&self, config: &[u8]) -> i32 {
        // SAFETY: the pointer and length describe `config`, valid for the call.
        unsafe { (self.start)(config.as_ptr(), config.len()) }
    }

    #[expect(unsafe_code, reason = "calls a C export with a pointer and length")]
    fn send(&self, frames: &[u8]) -> i32 {
        // SAFETY: the pointer and length describe `frames`, valid for the call.
        unsafe { (self.send)(frames.as_ptr(), frames.len()) }
    }

    #[expect(unsafe_code, reason = "calls a C export with a pointer and capacity")]
    fn recv(&self, buf: &mut [u8]) -> isize {
        // SAFETY: the pointer and capacity describe `buf`, writable for the call.
        unsafe { (self.recv)(buf.as_mut_ptr(), buf.len()) }
    }
}
