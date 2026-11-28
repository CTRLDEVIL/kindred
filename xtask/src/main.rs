use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    match Path::new(env!("CARGO_MANIFEST_DIR")).parent() {
        Some(root) => kindred_checks::run_cli(root),
        None => ExitCode::FAILURE,
    }
}
