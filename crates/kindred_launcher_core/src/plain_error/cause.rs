#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCause {
    FileNotFound,
    PermissionDenied,
    FileInUse,
    DiskFull,
    NetworkDown,
    ServerAnsweredAnError,
    BadDownload,
    Unknown,
}
