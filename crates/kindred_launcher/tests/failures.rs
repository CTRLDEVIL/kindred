use std::io::{self, ErrorKind};
use std::path::PathBuf;

use kindred_launcher::launcher::{FailureLines, FailureLog};
use kindred_launcher_core::logs::LogWriter;
use kindred_launcher_core::plain_error::plain_error;

const SCRATCH_DIR: &str = "../../target/test-scratch/kindred_launcher/failures";

fn raw_io_error(kind: ErrorKind) -> io::Error {
    io::Error::new(kind, "raw os detail 0xBEEF")
}

#[test]
fn a_recorded_failure_shows_the_plain_line_and_writes_the_detail_to_the_log_file() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(SCRATCH_DIR);
    let _ = std::fs::remove_dir_all(&dir);
    let mut writer = LogWriter::start(&dir, "launcher.log", "abc1234").expect("writer");
    let mut log = vec!["earlier line".to_owned()];
    let mut failures = FailureLog::default();
    failures.record(
        &mut log,
        plain_error("save the logs", &raw_io_error(ErrorKind::PermissionDenied)),
    );
    assert_eq!(log.len(), 2);
    assert!(!log[1].contains("0xBEEF"));
    failures.write_details_before(&mut writer, log.len());
    let file = std::fs::read_to_string(dir.join("launcher.log")).expect("log file");
    assert!(file.contains("detail: save the logs: raw os detail 0xBEEF"));
}

#[test]
fn a_report_of_lines_keeps_each_detail_beside_its_own_line() {
    let mut first = FailureLines::default();
    first.line("installed");
    first.failure(plain_error(
        "add the override",
        &raw_io_error(ErrorKind::NotFound),
    ));
    let mut all = FailureLines::default();
    all.line("started");
    all.append(first);
    assert_eq!(all.lines.len(), 3);
    assert_eq!(all.details.len(), 1);
    assert_eq!(all.details[0].0, 2);

    let mut log = vec!["a".to_owned(), "b".to_owned()];
    let mut failures = FailureLog::default();
    failures.record_lines(&mut log, all);
    assert_eq!(log.len(), 5);
    assert_eq!(failures.details().len(), 1);
    assert!(failures.details()[0].contains("0xBEEF"));
    assert!(!log.join("\n").contains("0xBEEF"));
}
