use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use sha2::{Digest, Sha256};

use crate::prerequisites::{DOWNLOAD_TIMEOUT_SECONDS, PrerequisiteError};

const COPY_CHUNK_BYTES: usize = 64 * 1024;

pub fn copy_verified(
    reader: impl Read,
    destination: &Path,
    name: &str,
    expected_sha256: &str,
    expected_size: Option<u64>,
    on_progress: &mut dyn FnMut(u64),
) -> Result<(), PrerequisiteError> {
    copy_verified_unless_cancelled(
        reader,
        destination,
        name,
        expected_sha256,
        expected_size,
        &AtomicBool::new(false),
        on_progress,
    )
}

pub(super) fn copy_verified_unless_cancelled(
    mut reader: impl Read,
    destination: &Path,
    name: &str,
    expected_sha256: &str,
    expected_size: Option<u64>,
    cancel: &AtomicBool,
    on_progress: &mut dyn FnMut(u64),
) -> Result<(), PrerequisiteError> {
    let io_error = |error: std::io::Error| {
        PrerequisiteError::Io(destination.display().to_string(), error.to_string())
    };
    let mut file = std::fs::File::create(destination).map_err(io_error)?;
    let mut hasher = Sha256::new();
    let mut chunk = vec![0u8; COPY_CHUNK_BYTES];
    let mut written: u64 = 0;
    let copied = loop {
        if cancel.load(Ordering::Relaxed) {
            break Err(PrerequisiteError::Cancelled(name.to_string()));
        }
        let read = match reader.read(&mut chunk) {
            Ok(read) => read,
            Err(error) => {
                break Err(PrerequisiteError::Network(
                    name.to_string(),
                    error.to_string(),
                ));
            }
        };
        if read == 0 {
            break Ok(());
        }
        hasher.update(&chunk[..read]);
        if let Err(error) = file.write_all(&chunk[..read]) {
            break Err(io_error(error));
        }
        written += read as u64;
        on_progress(written);
    };
    drop(file);
    let actual: String = hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let size_ok = expected_size.is_none_or(|size| size == written);
    let result = copied.and_then(|()| {
        if size_ok && actual.eq_ignore_ascii_case(expected_sha256) {
            Ok(())
        } else {
            Err(PrerequisiteError::HashMismatch(name.to_string()))
        }
    });
    if result.is_err() {
        let _ = std::fs::remove_file(destination);
    }
    result
}

pub(super) fn open_download(
    url: &str,
    user_agent: &str,
) -> Result<impl Read + use<>, PrerequisiteError> {
    let network =
        |error: ureq::Error| PrerequisiteError::Network(url.to_string(), error.to_string());
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(DOWNLOAD_TIMEOUT_SECONDS)))
        .user_agent(user_agent)
        .build()
        .into();
    let response = agent.get(url).call().map_err(network)?;
    Ok(response.into_body().into_reader())
}
