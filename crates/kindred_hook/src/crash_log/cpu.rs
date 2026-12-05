use windows_sys::Win32::System::Diagnostics::Debug::CONTEXT;

use crate::crash_report::CrashRegisters;

#[cfg(target_arch = "x86_64")]
pub(super) use windows_sys::Win32::System::Diagnostics::Debug::{
    CONTEXT_CONTROL_AMD64 as CONTEXT_CONTROL, CONTEXT_INTEGER_AMD64 as CONTEXT_INTEGER,
};
#[cfg(target_arch = "x86")]
pub(super) use windows_sys::Win32::System::Diagnostics::Debug::{
    CONTEXT_CONTROL_X86 as CONTEXT_CONTROL, CONTEXT_INTEGER_X86 as CONTEXT_INTEGER,
};

pub(super) const STACK_WORD_BYTES: usize = size_of::<usize>();

#[cfg(target_arch = "x86_64")]
pub(super) fn stack_pointer(context: &CONTEXT) -> u64 {
    context.Rsp
}

#[cfg(target_arch = "x86")]
pub(super) fn stack_pointer(context: &CONTEXT) -> u64 {
    u64::from(context.Esp)
}

#[cfg(target_arch = "x86_64")]
pub(super) fn instruction_pointer(context: &CONTEXT) -> u64 {
    context.Rip
}

#[cfg(target_arch = "x86")]
pub(super) fn instruction_pointer(context: &CONTEXT) -> u64 {
    u64::from(context.Eip)
}

#[cfg(target_arch = "x86_64")]
pub(super) fn registers(context: &CONTEXT) -> CrashRegisters {
    CrashRegisters {
        rax: context.Rax,
        rbx: context.Rbx,
        rcx: context.Rcx,
        rdx: context.Rdx,
        rsi: context.Rsi,
        rdi: context.Rdi,
        rbp: context.Rbp,
        rsp: context.Rsp,
        r8: context.R8,
        r9: context.R9,
        r10: context.R10,
        r11: context.R11,
        r12: context.R12,
        r13: context.R13,
        r14: context.R14,
        r15: context.R15,
    }
}

/// The report's 64-bit register slots hold the 32-bit registers of the same role; r8 to r15 do not exist and stay zero.
#[cfg(target_arch = "x86")]
pub(super) fn registers(context: &CONTEXT) -> CrashRegisters {
    CrashRegisters {
        rax: u64::from(context.Eax),
        rbx: u64::from(context.Ebx),
        rcx: u64::from(context.Ecx),
        rdx: u64::from(context.Edx),
        rsi: u64::from(context.Esi),
        rdi: u64::from(context.Edi),
        rbp: u64::from(context.Ebp),
        rsp: u64::from(context.Esp),
        ..CrashRegisters::default()
    }
}
