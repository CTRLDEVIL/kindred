use std::collections::HashMap;
use std::io::Read;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::setup::state::write_atomically;
use crate::setup::{HASH_CHUNK_BYTES, SetupError};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct CacheEntry {
    size: u64,
    mtime_secs: u64,
    mtime_nanos: u32,
    sha256: String,
}

struct FileStamp {
    size: u64,
    mtime_secs: u64,
    mtime_nanos: u32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct HashCache {
    entries: HashMap<String, CacheEntry>,
}

impl HashCache {
    pub fn load(path: &Path) -> Self {
        std::fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> Result<(), SetupError> {
        let bytes =
            serde_json::to_vec(self).map_err(|error| SetupError::Release(error.to_string()))?;
        write_atomically(path, &bytes)
    }

    pub fn has_fresh_entry(&self, file: &Path) -> bool {
        file_stamp(file).is_ok_and(|stamp| {
            self.entries
                .get(&file.display().to_string())
                .is_some_and(|entry| entry.matches(&stamp))
        })
    }

    pub fn sha256_of(
        &mut self,
        file: &Path,
        cancel: &AtomicBool,
        on_bytes: &mut dyn FnMut(u64),
    ) -> Result<String, SetupError> {
        let stamp = file_stamp(file).map_err(|error| SetupError::io(file, &error))?;
        let key = file.display().to_string();
        if let Some(entry) = self.entries.get(&key).filter(|entry| entry.matches(&stamp)) {
            on_bytes(stamp.size);
            return Ok(entry.sha256.clone());
        }
        let sha256 = hash_file(file, cancel, on_bytes)?;
        self.entries.insert(
            key,
            CacheEntry {
                size: stamp.size,
                mtime_secs: stamp.mtime_secs,
                mtime_nanos: stamp.mtime_nanos,
                sha256: sha256.clone(),
            },
        );
        Ok(sha256)
    }
}

impl CacheEntry {
    fn matches(&self, stamp: &FileStamp) -> bool {
        self.size == stamp.size
            && self.mtime_secs == stamp.mtime_secs
            && self.mtime_nanos == stamp.mtime_nanos
    }
}

fn file_stamp(file: &Path) -> std::io::Result<FileStamp> {
    let metadata = std::fs::metadata(file)?;
    let modified = metadata
        .modified()?
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    Ok(FileStamp {
        size: metadata.len(),
        mtime_secs: modified.as_secs(),
        mtime_nanos: modified.subsec_nanos(),
    })
}

fn hash_file(
    file: &Path,
    cancel: &AtomicBool,
    on_bytes: &mut dyn FnMut(u64),
) -> Result<String, SetupError> {
    let io_error = |error: std::io::Error| SetupError::io(file, &error);
    let mut reader = std::fs::File::open(file).map_err(io_error)?;
    let mut hasher = Sha256::new();
    let mut chunk = vec![0u8; HASH_CHUNK_BYTES];
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(SetupError::Cancelled);
        }
        let read = reader.read(&mut chunk).map_err(io_error)?;
        if read == 0 {
            break;
        }
        hasher.update(&chunk[..read]);
        on_bytes(read as u64);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}
