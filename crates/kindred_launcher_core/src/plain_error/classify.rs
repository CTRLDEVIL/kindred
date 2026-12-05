use std::error::Error;
use std::io::{self, ErrorKind};

use crate::plain_error::ErrorCause;

const STATUS_LEAD_INS: &[&str] = &["http status:", "http", "answered", "request ("];
const NOT_FOUND_PHRASES: &[&str] = &[
    "no such file",
    "not found",
    "cannot find the file",
    "cannot find the path",
    "os error 2)",
    "os error 3)",
];
const PERMISSION_PHRASES: &[&str] = &[
    "permission denied",
    "access is denied",
    "operation not permitted",
    "os error 13)",
];
const FILE_IN_USE_PHRASES: &[&str] = &[
    "used by another process",
    "text file busy",
    "resource busy",
    "device or resource busy",
];
const DISK_FULL_PHRASES: &[&str] = &[
    "no space left",
    "not enough space",
    "disk full",
    "disk quota",
    "os error 28)",
    "os error 112)",
];
const NETWORK_PHRASES: &[&str] = &[
    "timed out",
    "timeout",
    "connection refused",
    "connection reset",
    "connection closed",
    "connection aborted",
    "network is unreachable",
    "could not reach",
    "error sending request",
    "dns error",
    "failed to lookup",
    "name resolution",
    "not connected",
    "offline",
];
const SERVER_ERROR_PHRASES: &[&str] = &[
    "refused the request",
    "status code",
    "http status",
    "server error",
    "bad gateway",
    "service unavailable",
    "forbidden",
    "unauthorized",
    "rate limit",
];
const BAD_DOWNLOAD_PHRASES: &[&str] = &[
    "does not match",
    "checksum",
    "signature",
    "not valid",
    "corrupt",
    "unexpected end of",
    "invalid gzip",
    "stale",
];

#[cfg(windows)]
const FILE_IN_USE_OS_CODES: &[i32] = &[32, 33];
#[cfg(not(windows))]
const FILE_IN_USE_OS_CODES: &[i32] = &[26];

pub fn cause_of_error(error: &(dyn Error + 'static)) -> ErrorCause {
    let mut text = String::new();
    let mut link: Option<&(dyn Error + 'static)> = Some(error);
    while let Some(current) = link {
        if let Some(io_error) = current.downcast_ref::<io::Error>()
            && let Some(cause) = cause_of_io_error(io_error)
        {
            return cause;
        }
        text.push_str(&current.to_string());
        text.push(' ');
        link = current.source();
    }
    cause_of_text(&text)
}

pub fn cause_of_text(text: &str) -> ErrorCause {
    let lower = text.to_lowercase();
    let has = |phrases: &[&str]| phrases.iter().any(|phrase| lower.contains(phrase));
    if has_server_error_status(&lower) {
        ErrorCause::ServerAnsweredAnError
    } else if has(DISK_FULL_PHRASES) {
        ErrorCause::DiskFull
    } else if has(FILE_IN_USE_PHRASES) {
        ErrorCause::FileInUse
    } else if has(PERMISSION_PHRASES) {
        ErrorCause::PermissionDenied
    } else if has(NETWORK_PHRASES) {
        ErrorCause::NetworkDown
    } else if has(SERVER_ERROR_PHRASES) {
        ErrorCause::ServerAnsweredAnError
    } else if has(BAD_DOWNLOAD_PHRASES) {
        ErrorCause::BadDownload
    } else if has(NOT_FOUND_PHRASES) {
        ErrorCause::FileNotFound
    } else {
        ErrorCause::Unknown
    }
}

fn cause_of_io_error(error: &io::Error) -> Option<ErrorCause> {
    if error
        .raw_os_error()
        .is_some_and(|code| FILE_IN_USE_OS_CODES.contains(&code))
    {
        return Some(ErrorCause::FileInUse);
    }
    match error.kind() {
        ErrorKind::NotFound => Some(ErrorCause::FileNotFound),
        ErrorKind::PermissionDenied => Some(ErrorCause::PermissionDenied),
        ErrorKind::ResourceBusy | ErrorKind::ExecutableFileBusy => Some(ErrorCause::FileInUse),
        ErrorKind::StorageFull | ErrorKind::QuotaExceeded => Some(ErrorCause::DiskFull),
        ErrorKind::TimedOut
        | ErrorKind::ConnectionRefused
        | ErrorKind::ConnectionReset
        | ErrorKind::ConnectionAborted
        | ErrorKind::NotConnected
        | ErrorKind::NetworkDown
        | ErrorKind::NetworkUnreachable
        | ErrorKind::HostUnreachable
        | ErrorKind::BrokenPipe => Some(ErrorCause::NetworkDown),
        ErrorKind::InvalidData | ErrorKind::UnexpectedEof => Some(ErrorCause::BadDownload),
        _ => None,
    }
}

fn has_server_error_status(lower: &str) -> bool {
    STATUS_LEAD_INS.iter().any(|lead_in| {
        lower.match_indices(lead_in).any(|(at, _)| {
            let after = lower[at + lead_in.len()..].trim_start_matches([' ', ':', '(']);
            let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
            digits.len() == 3 && matches!(digits.as_bytes()[0], b'4' | b'5')
        })
    })
}
