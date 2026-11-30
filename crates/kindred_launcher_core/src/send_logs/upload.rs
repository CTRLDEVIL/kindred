use std::time::Duration;

use crate::send_logs::{SEND_LOGS_KEY_HEADER, SEND_LOGS_TIMEOUT_SECONDS};

const STATUS_FORBIDDEN: u16 = 403;
const STATUS_TOO_LARGE: u16 = 413;
const STATUS_TOO_MANY: u16 = 429;

pub fn put_send_logs(url: &str, key: &str, body: &[u8]) -> Result<(), String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(SEND_LOGS_TIMEOUT_SECONDS)))
        .build()
        .into();
    agent
        .put(url)
        .header(SEND_LOGS_KEY_HEADER, key)
        .header("Content-Type", "application/zip")
        .send(body)
        .map(|_| ())
        .map_err(|error| send_logs_failure_text(&error))
}

pub fn send_logs_failure_text(error: &ureq::Error) -> String {
    match error {
        ureq::Error::StatusCode(STATUS_FORBIDDEN) => "refused".to_owned(),
        ureq::Error::StatusCode(STATUS_TOO_LARGE) => "too large".to_owned(),
        ureq::Error::StatusCode(STATUS_TOO_MANY) => "slow down".to_owned(),
        ureq::Error::StatusCode(code) => format!("server {code}"),
        ureq::Error::Timeout(_) => "timed out".to_owned(),
        _ => "no connection".to_owned(),
    }
}
