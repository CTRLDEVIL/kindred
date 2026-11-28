use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartError {
    Unsupported,
    LoadFailed { path: String, code: u32 },
    ExportMissing(&'static str),
    BadPointer,
    BadConfig,
    ThreadFailed,
    Unknown(i32),
}

impl fmt::Display for StartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsupported => f.write_str("the overlay only runs on Windows"),
            Self::LoadFailed { path, code } => {
                write!(f, "could not load {path}: Windows error {code}")
            }
            Self::ExportMissing(name) => write!(f, "the overlay DLL has no export {name}"),
            Self::BadPointer => f.write_str("the overlay rejected the config pointer"),
            Self::BadConfig => f.write_str("the overlay rejected the config"),
            Self::ThreadFailed => f.write_str("the overlay could not start its install thread"),
            Self::Unknown(code) => write!(f, "the overlay start returned {code}"),
        }
    }
}

impl std::error::Error for StartError {}
