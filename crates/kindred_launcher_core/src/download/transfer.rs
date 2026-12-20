use std::ffi::OsString;
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use backon::{BackoffBuilder, ExponentialBuilder};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use ureq::http::{HeaderMap, header};

use crate::download::error::FailureKind;
use crate::download::error::TransferError;
use crate::download::{
    DEFAULT_ATTEMPTS, DEFAULT_RETRY_MAX_DELAY_SECONDS, DEFAULT_RETRY_MIN_DELAY_SECONDS,
    DEFAULT_STALL_TIMEOUT_SECONDS, PART_RECORD_SUFFIX, PART_SUFFIX,
};
use crate::plain_error::PlainError;

const CHUNK_BYTES: usize = 64 * 1024;
const STOP_POLL_INTERVAL: Duration = Duration::from_millis(50);
const STATUS_PARTIAL_CONTENT: u16 = 206;
const STATUS_OK: u16 = 200;
const STATUS_RANGE_NOT_SATISFIABLE: u16 = 416;
const STATUS_REQUEST_TIMEOUT: u16 = 408;
const STATUS_TOO_MANY_REQUESTS: u16 = 429;

#[derive(Clone, Debug)]
pub struct FileJob {
    pub name: String,
    pub url: String,
    pub destination: PathBuf,
    pub size: Option<u64>,
    pub sha256: Option<String>,
}

#[derive(Clone, Debug)]
pub struct TransferSettings {
    pub user_agent: String,
    pub attempts: usize,
    pub retry_min_delay: Duration,
    pub retry_max_delay: Duration,
    pub stall_timeout: Duration,
}

#[derive(Debug, Default)]
pub struct StopFlags {
    pub pause: AtomicBool,
    pub cancel: AtomicBool,
}

struct Stop<'a> {
    pause: &'a AtomicBool,
    cancel: &'a AtomicBool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransferEnd {
    Done,
    Paused,
    Cancelled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransferEvent {
    Checking,
    Downloading,
    Size(u64),
    Bytes(u64),
}

#[derive(Debug)]
pub struct TransferFailure {
    pub plain: PlainError,
    pub kind: FailureKind,
}

#[derive(Serialize, Deserialize)]
struct PartRecord {
    validator: Option<String>,
    total: Option<u64>,
}

enum Progress {
    Finished,
    Stopped,
}

struct ContentRange {
    start: u64,
    total: Option<u64>,
}

impl TransferSettings {
    pub fn new(user_agent: &str) -> Self {
        Self {
            user_agent: user_agent.to_string(),
            attempts: DEFAULT_ATTEMPTS,
            retry_min_delay: Duration::from_secs(DEFAULT_RETRY_MIN_DELAY_SECONDS),
            retry_max_delay: Duration::from_secs(DEFAULT_RETRY_MAX_DELAY_SECONDS),
            stall_timeout: Duration::from_secs(DEFAULT_STALL_TIMEOUT_SECONDS),
        }
    }
}

impl Stop<'_> {
    fn requested(&self) -> bool {
        self.pause.load(Ordering::Relaxed) || self.cancel.load(Ordering::Relaxed)
    }
}

pub fn transfer_file(
    job: &FileJob,
    settings: &TransferSettings,
    stop: &StopFlags,
    on_event: &mut dyn FnMut(TransferEvent),
) -> Result<TransferEnd, PlainError> {
    let stop = Stop {
        pause: &stop.pause,
        cancel: &stop.cancel,
    };
    run_transfer(job, settings, &stop, on_event).map_err(|failure| failure.plain)
}

pub fn transfer_file_unless_cancelled(
    job: &FileJob,
    settings: &TransferSettings,
    cancel: &AtomicBool,
    on_event: &mut dyn FnMut(TransferEvent),
) -> Result<TransferEnd, TransferFailure> {
    let never_paused = AtomicBool::new(false);
    let stop = Stop {
        pause: &never_paused,
        cancel,
    };
    run_transfer(job, settings, &stop, on_event)
}

fn run_transfer(
    job: &FileJob,
    settings: &TransferSettings,
    stop: &Stop,
    on_event: &mut dyn FnMut(TransferEvent),
) -> Result<TransferEnd, TransferFailure> {
    let what = format!("download {}", job.name);
    let into_plain = |error: TransferError| TransferFailure {
        kind: error.kind(),
        plain: error.into_plain(&what),
    };
    match already_present(job, stop, on_event).map_err(into_plain)? {
        Some(Progress::Finished) => return Ok(TransferEnd::Done),
        Some(Progress::Stopped) => return Ok(end_for_stop(job, stop)),
        None => {}
    }
    // A blocked read only ends at the stall timeout, so stopping a stalled connection can take that long.
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .user_agent(&settings.user_agent)
        .timeout_connect(Some(settings.stall_timeout))
        .timeout_per_read(Some(settings.stall_timeout))
        .build()
        .into();
    let mut delays = ExponentialBuilder::default()
        .with_min_delay(settings.retry_min_delay)
        .with_max_delay(settings.retry_max_delay)
        .with_jitter()
        .with_max_times(settings.attempts.saturating_sub(1))
        .build();
    loop {
        match attempt(job, &agent, stop, on_event) {
            Ok(Progress::Finished) => return Ok(TransferEnd::Done),
            Ok(Progress::Stopped) => return Ok(end_for_stop(job, stop)),
            Err(error) if error.is_retryable() => match delays.next() {
                Some(delay) => {
                    if wait_unless_stopped(delay, stop) {
                        return Ok(end_for_stop(job, stop));
                    }
                }
                None => return Err(into_plain(error)),
            },
            Err(error) => return Err(into_plain(error)),
        }
    }
}

fn end_for_stop(job: &FileJob, stop: &Stop) -> TransferEnd {
    if stop.cancel.load(Ordering::Relaxed) {
        remove_part(&job.destination);
        TransferEnd::Cancelled
    } else {
        TransferEnd::Paused
    }
}

fn wait_unless_stopped(delay: Duration, stop: &Stop) -> bool {
    let deadline = Instant::now() + delay;
    while !stop.requested() {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return false;
        }
        std::thread::sleep(left.min(STOP_POLL_INTERVAL));
    }
    true
}

fn already_present(
    job: &FileJob,
    stop: &Stop,
    on_event: &mut dyn FnMut(TransferEvent),
) -> Result<Option<Progress>, TransferError> {
    let Ok(metadata) = std::fs::metadata(&job.destination) else {
        return Ok(None);
    };
    let matches = match (&job.sha256, job.size) {
        (Some(expected), _) => {
            on_event(TransferEvent::Checking);
            let mut hasher = Sha256::new();
            if !hash_file(&job.destination, &mut hasher, stop)? {
                return Ok(Some(Progress::Stopped));
            }
            hex(&hasher.finalize()).eq_ignore_ascii_case(expected)
        }
        (None, Some(size)) => metadata.len() == size,
        (None, None) => false,
    };
    if !matches {
        return Ok(None);
    }
    on_event(TransferEvent::Size(metadata.len()));
    on_event(TransferEvent::Bytes(metadata.len()));
    Ok(Some(Progress::Finished))
}

fn attempt(
    job: &FileJob,
    agent: &ureq::Agent,
    stop: &Stop,
    on_event: &mut dyn FnMut(TransferEvent),
) -> Result<Progress, TransferError> {
    let part = with_suffix(&job.destination, PART_SUFFIX);
    let record_path = with_suffix(&job.destination, PART_RECORD_SUFFIX);
    if let Some(parent) = job.destination.parent() {
        std::fs::create_dir_all(parent).map_err(io_error(parent))?;
    }
    let part_length = std::fs::metadata(&part).map_or(0, |metadata| metadata.len());
    let record: Option<PartRecord> = std::fs::read_to_string(&record_path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok());
    let validator = record.as_ref().and_then(|record| record.validator.clone());
    let resumable = part_length > 0 && (validator.is_some() || job.sha256.is_some());
    let offset = if resumable { part_length } else { 0 };

    let mut hasher = Sha256::new();
    if offset > 0 && job.sha256.is_some() {
        on_event(TransferEvent::Checking);
        if !hash_file(&part, &mut hasher, stop)? {
            return Ok(Progress::Stopped);
        }
    }

    let mut request = agent.get(&job.url);
    if offset > 0 {
        request = request.header(header::RANGE, format!("bytes={offset}-"));
        if let Some(validator) = &validator {
            request = request.header(header::IF_RANGE, validator.as_str());
        }
    }
    let response = request
        .call()
        .map_err(|error| TransferError::Network(error.to_string()))?;
    let status = response.status().as_u16();
    let headers = response.headers();

    let (start, total, mut file) = match status {
        STATUS_PARTIAL_CONTENT => {
            let range = content_range(headers);
            if offset == 0 || range.as_ref().map(|range| range.start) != Some(offset) {
                remove_part(&job.destination);
                return Err(TransferError::WrongRange);
            }
            let file = OpenOptions::new()
                .append(true)
                .open(&part)
                .map_err(io_error(&part))?;
            (offset, range.and_then(|range| range.total), file)
        }
        STATUS_OK => {
            hasher = Sha256::new();
            let total = header_text(headers, &header::CONTENT_LENGTH)
                .and_then(|length| length.parse::<u64>().ok());
            // Truncate before recording the new validator: a crash in between must leave an empty
            // part, never old bytes under a validator that belongs to different content.
            let file = File::create(&part).map_err(io_error(&part))?;
            let record = PartRecord {
                validator: response_validator(headers),
                total,
            };
            let text = serde_json::to_string(&record).expect("a part record always serializes");
            std::fs::write(&record_path, text).map_err(io_error(&record_path))?;
            (0, total, file)
        }
        STATUS_RANGE_NOT_SATISFIABLE if offset > 0 => {
            let expected = job.size.or(record.and_then(|record| record.total));
            if expected != Some(offset) {
                remove_part(&job.destination);
                return Err(TransferError::WrongRange);
            }
            return finish(job, hasher, offset, on_event);
        }
        STATUS_REQUEST_TIMEOUT | STATUS_TOO_MANY_REQUESTS | 500..=599 => {
            return Err(TransferError::ServerBusy(status));
        }
        _ => return Err(TransferError::Rejected(status)),
    };

    let expected = total.or(job.size);
    on_event(TransferEvent::Downloading);
    if let Some(expected) = expected {
        on_event(TransferEvent::Size(expected));
    }
    on_event(TransferEvent::Bytes(start));
    let mut reader = response.into_body().into_reader();
    let mut chunk = vec![0u8; CHUNK_BYTES];
    let mut received = start;
    loop {
        if stop.requested() {
            return Ok(Progress::Stopped);
        }
        let read = reader
            .read(&mut chunk)
            .map_err(|error| TransferError::Network(error.to_string()))?;
        if read == 0 {
            break;
        }
        file.write_all(&chunk[..read]).map_err(io_error(&part))?;
        if job.sha256.is_some() {
            hasher.update(&chunk[..read]);
        }
        received += read as u64;
        if let Some(limit) = expected
            && received > limit
        {
            drop(file);
            remove_part(&job.destination);
            return Err(TransferError::Damaged(format!(
                "{} sent more than its expected {limit} bytes",
                job.name
            )));
        }
        on_event(TransferEvent::Bytes(received));
    }
    drop(file);
    if let Some(expected) = expected
        && received < expected
    {
        return Err(TransferError::ShortBody { received, expected });
    }
    finish(job, hasher, received, on_event)
}

fn finish(
    job: &FileJob,
    hasher: Sha256,
    received: u64,
    on_event: &mut dyn FnMut(TransferEvent),
) -> Result<Progress, TransferError> {
    if job.sha256.is_some() {
        on_event(TransferEvent::Checking);
    }
    let damaged = |why: String| {
        remove_part(&job.destination);
        TransferError::Damaged(why)
    };
    if let Some(size) = job.size
        && size != received
    {
        return Err(damaged(format!(
            "{} does not match its expected size: expected {size} bytes, found {received}",
            job.name
        )));
    }
    if let Some(expected) = &job.sha256 {
        let found = hex(&hasher.finalize());
        if !found.eq_ignore_ascii_case(expected) {
            return Err(damaged(format!(
                "{} does not match its expected checksum: expected {expected}, found {found}",
                job.name
            )));
        }
    }
    let part = with_suffix(&job.destination, PART_SUFFIX);
    std::fs::rename(&part, &job.destination).map_err(io_error(&part))?;
    let _ = std::fs::remove_file(with_suffix(&job.destination, PART_RECORD_SUFFIX));
    Ok(Progress::Finished)
}

fn hash_file(path: &Path, hasher: &mut Sha256, stop: &Stop) -> Result<bool, TransferError> {
    let mut file = File::open(path).map_err(io_error(path))?;
    let mut chunk = vec![0u8; CHUNK_BYTES];
    loop {
        if stop.requested() {
            return Ok(false);
        }
        let read = file.read(&mut chunk).map_err(io_error(path))?;
        if read == 0 {
            return Ok(true);
        }
        hasher.update(&chunk[..read]);
    }
}

pub fn remove_part(destination: &Path) {
    let _ = std::fs::remove_file(with_suffix(destination, PART_SUFFIX));
    let _ = std::fs::remove_file(with_suffix(destination, PART_RECORD_SUFFIX));
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name: OsString = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

fn io_error(path: &Path) -> impl FnOnce(std::io::Error) -> TransferError {
    let shown = path.display().to_string();
    move |error| TransferError::Io(shown, error)
}

fn header_text<'a>(headers: &'a HeaderMap, name: &header::HeaderName) -> Option<&'a str> {
    headers.get(name).and_then(|value| value.to_str().ok())
}

fn response_validator(headers: &HeaderMap) -> Option<String> {
    header_text(headers, &header::ETAG)
        .filter(|etag| !etag.starts_with("W/"))
        .or_else(|| header_text(headers, &header::LAST_MODIFIED))
        .map(str::to_string)
}

fn content_range(headers: &HeaderMap) -> Option<ContentRange> {
    let value = header_text(headers, &header::CONTENT_RANGE)?.strip_prefix("bytes ")?;
    let (span, total) = value.split_once('/')?;
    Some(ContentRange {
        start: span.split_once('-')?.0.parse().ok()?,
        total: total.parse().ok(),
    })
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
