use super::{SendError, StartError};

const START_OK: i32 = 0;
const START_ALREADY_RUNNING: i32 = 1;
const START_BAD_POINTER: i32 = -1;
const START_BAD_CONFIG: i32 = -2;
const START_THREAD_FAILED: i32 = -3;
const SEND_OK: i32 = 0;
const SEND_BAD_POINTER: i32 = -1;
const SEND_OVERFLOW: i32 = -2;
const SEND_MALFORMED: i32 = -3;

pub fn map_start_code(code: i32) -> Result<(), StartError> {
    match code {
        START_OK | START_ALREADY_RUNNING => Ok(()),
        START_BAD_POINTER => Err(StartError::BadPointer),
        START_BAD_CONFIG => Err(StartError::BadConfig),
        START_THREAD_FAILED => Err(StartError::ThreadFailed),
        other => Err(StartError::Unknown(other)),
    }
}

pub fn map_send_code(code: i32) -> Result<(), SendError> {
    match code {
        accepted if accepted >= SEND_OK => Ok(()),
        SEND_BAD_POINTER => Err(SendError::BadPointer),
        SEND_OVERFLOW => Err(SendError::Overflow),
        SEND_MALFORMED => Err(SendError::Malformed),
        other => Err(SendError::Unknown(other)),
    }
}
