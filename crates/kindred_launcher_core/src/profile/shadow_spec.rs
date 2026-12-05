#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShadowSpec {
    pub replaced_files: &'static [&'static str],
    pub writable_dirs: &'static [&'static str],
}
