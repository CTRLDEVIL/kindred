use kindred_overlay_client::{SendError, StartError, map_send_code, map_start_code};

#[test]
fn started_and_already_started_are_both_ok() {
    assert_eq!(map_start_code(0), Ok(()));
    assert_eq!(map_start_code(1), Ok(()));
}

#[test]
fn start_failures_map_to_errors() {
    assert_eq!(map_start_code(-1), Err(StartError::BadPointer));
    assert_eq!(map_start_code(-2), Err(StartError::BadConfig));
    assert_eq!(map_start_code(-3), Err(StartError::ThreadFailed));
    assert_eq!(map_start_code(9), Err(StartError::Unknown(9)));
}

#[test]
fn send_codes_map_to_errors() {
    assert_eq!(map_send_code(0), Ok(()));
    assert_eq!(map_send_code(1), Ok(()));
    assert_eq!(map_send_code(-1), Err(SendError::BadPointer));
    assert_eq!(map_send_code(-2), Err(SendError::Overflow));
    assert_eq!(map_send_code(-3), Err(SendError::Malformed));
    assert_eq!(map_send_code(-9), Err(SendError::Unknown(-9)));
}

#[cfg(not(windows))]
#[test]
fn start_is_unsupported_off_windows() {
    let result = kindred_overlay_client::start(
        std::path::Path::new("kindred_hosted.dll"),
        &kindred_overlay_client::OverlayConfig::new(),
    );
    assert!(matches!(result, Err(StartError::Unsupported)));
}
