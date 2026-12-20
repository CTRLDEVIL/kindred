use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use kindred_launcher_core::download::{
    FileJob, StopFlags, TransferEnd, TransferEvent, TransferSettings, remove_part, transfer_file,
};
use kindred_launcher_core::plain_error::PlainError;

use crate::download_support::{Reply, TestServer, sample_body, serve_file, sha_of};
use crate::scratch::fresh_dir;

const BODY_BYTES: usize = 300_000;
const CUT_BYTES: usize = 120_000;
const ETAG_ONE: &str = "\"v1\"";
const ETAG_TWO: &str = "\"v2\"";

fn settings() -> TransferSettings {
    let mut settings = TransferSettings::new("kindred-tests");
    settings.retry_min_delay = Duration::from_millis(10);
    settings.retry_max_delay = Duration::from_millis(40);
    settings.stall_timeout = Duration::from_millis(400);
    settings
}

fn job(server: &TestServer, dir: &Path, content: &[u8], with_sum: bool) -> FileJob {
    FileJob {
        name: "core.pak".to_string(),
        url: server.url("core.pak"),
        destination: dir.join("data").join("core.pak"),
        size: Some(content.len() as u64),
        sha256: with_sum.then(|| sha_of(content)),
    }
}

fn run(
    job: &FileJob,
    settings: &TransferSettings,
) -> (Result<TransferEnd, PlainError>, Vec<TransferEvent>) {
    let mut events = Vec::new();
    let result = transfer_file(job, settings, &StopFlags::default(), &mut |event| {
        events.push(event);
    });
    (result, events)
}

fn part_of(destination: &Path) -> PathBuf {
    PathBuf::from(format!("{}.part", destination.display()))
}

fn record_of(destination: &Path) -> PathBuf {
    PathBuf::from(format!("{}.part.json", destination.display()))
}

#[test]
fn a_clean_download_matches_its_sum_and_leaves_no_part() {
    let content = sample_body(BODY_BYTES, 1);
    let server = TestServer::start({
        let content = content.clone();
        move |_, _| Reply::ok(&content).header("ETag", ETAG_ONE)
    });
    let dir = fresh_dir("download_clean");
    let job = job(&server, &dir, &content, true);
    let (result, events) = run(&job, &settings());
    assert_eq!(result.expect("transfer succeeds"), TransferEnd::Done);
    assert_eq!(
        std::fs::read(&job.destination).expect("file exists"),
        content
    );
    assert!(!part_of(&job.destination).exists());
    assert!(!record_of(&job.destination).exists());
    assert_eq!(events.first(), Some(&TransferEvent::Downloading));
    assert!(events.contains(&TransferEvent::Checking));
    assert_eq!(events.last(), Some(&TransferEvent::Checking));
    assert!(events.contains(&TransferEvent::Bytes(BODY_BYTES as u64)));
}

#[test]
fn a_cut_connection_resumes_with_range_and_if_range() {
    let content = sample_body(BODY_BYTES, 2);
    let server = TestServer::start({
        let content = content.clone();
        move |request, index| {
            if index == 0 {
                serve_file(request, &content, ETAG_ONE).cut_after(CUT_BYTES)
            } else {
                serve_file(request, &content, ETAG_ONE)
            }
        }
    });
    let dir = fresh_dir("download_resume");
    let job = job(&server, &dir, &content, true);
    let (result, _) = run(&job, &settings());
    assert_eq!(result.expect("transfer succeeds"), TransferEnd::Done);
    assert_eq!(
        std::fs::read(&job.destination).expect("file exists"),
        content
    );
    let requests = server.requests();
    assert_eq!(requests.len(), 2);
    let range = requests[1].range.as_deref().expect("resume sends Range");
    let resumed_from: usize = range
        .trim_start_matches("bytes=")
        .trim_end_matches('-')
        .parse()
        .expect("range start is a number");
    assert!(resumed_from > 0 && resumed_from <= CUT_BYTES);
    assert_eq!(requests[1].if_range.as_deref(), Some(ETAG_ONE));
}

#[test]
fn a_busy_server_is_retried() {
    let content = sample_body(BODY_BYTES, 3);
    let server = TestServer::start({
        let content = content.clone();
        move |_, index| {
            if index < 2 {
                Reply::status(503)
            } else {
                Reply::ok(&content)
            }
        }
    });
    let dir = fresh_dir("download_busy");
    let job = job(&server, &dir, &content, false);
    let (result, _) = run(&job, &settings());
    assert_eq!(result.expect("transfer succeeds"), TransferEnd::Done);
    assert_eq!(server.requests().len(), 3);
}

#[test]
fn a_wrong_sum_fails_naming_the_file_and_leaves_nothing() {
    let content = sample_body(BODY_BYTES, 4);
    let other = sample_body(BODY_BYTES, 5);
    let server = TestServer::start({
        let content = content.clone();
        move |_, _| Reply::ok(&content).header("ETag", ETAG_ONE)
    });
    let dir = fresh_dir("download_wrong_sum");
    let mut job = job(&server, &dir, &content, false);
    job.sha256 = Some(sha_of(&other));
    let (result, _) = run(&job, &settings());
    let error = result.expect_err("a wrong sum fails");
    assert!(error.player.contains("core.pak"), "{}", error.player);
    assert!(error.detail.contains(&sha_of(&other)));
    assert!(!job.destination.exists());
    assert!(!part_of(&job.destination).exists());
    assert!(!record_of(&job.destination).exists());
    assert_eq!(server.requests().len(), 1);
}

#[test]
fn a_server_that_ignores_range_restarts_the_file() {
    let content = sample_body(BODY_BYTES, 6);
    let server = TestServer::start({
        let content = content.clone();
        move |_, index| {
            if index == 0 {
                Reply::ok(&content).cut_after(CUT_BYTES)
            } else {
                Reply::ok(&content)
            }
        }
    });
    let dir = fresh_dir("download_ignores_range");
    let job = job(&server, &dir, &content, true);
    let (result, _) = run(&job, &settings());
    assert_eq!(result.expect("transfer succeeds"), TransferEnd::Done);
    assert_eq!(
        std::fs::read(&job.destination).expect("file exists"),
        content
    );
    let requests = server.requests();
    assert_eq!(requests.len(), 2);
    assert!(requests[1].range.is_some());
    assert!(requests[1].if_range.is_none());
}

#[test]
fn content_changed_between_attempts_restarts_from_zero() {
    let old = sample_body(BODY_BYTES, 7);
    let new = sample_body(BODY_BYTES, 8);
    let server = TestServer::start({
        let (old, new) = (old.clone(), new.clone());
        move |request, index| {
            if index == 0 {
                serve_file(request, &old, ETAG_ONE).cut_after(CUT_BYTES)
            } else {
                serve_file(request, &new, ETAG_TWO)
            }
        }
    });
    let dir = fresh_dir("download_changed");
    let job = job(&server, &dir, &new, true);
    let (result, _) = run(&job, &settings());
    assert_eq!(result.expect("transfer succeeds"), TransferEnd::Done);
    assert_eq!(std::fs::read(&job.destination).expect("file exists"), new);
    let requests = server.requests();
    assert_eq!(requests[1].if_range.as_deref(), Some(ETAG_ONE));
}

#[test]
fn a_stalled_body_times_out_and_is_retried() {
    let content = sample_body(BODY_BYTES, 9);
    let server = TestServer::start({
        let content = content.clone();
        move |request, index| {
            if index == 0 {
                serve_file(request, &content, ETAG_ONE).stall_after(20_000, Duration::from_secs(3))
            } else {
                serve_file(request, &content, ETAG_ONE)
            }
        }
    });
    let dir = fresh_dir("download_stalled");
    let job = job(&server, &dir, &content, true);
    let started = Instant::now();
    let (result, _) = run(&job, &settings());
    assert_eq!(result.expect("transfer succeeds"), TransferEnd::Done);
    assert!(started.elapsed() < Duration::from_secs(3));
    assert_eq!(
        std::fs::read(&job.destination).expect("file exists"),
        content
    );
    assert!(server.requests()[1].range.is_some());
}

#[test]
fn range_not_satisfiable_on_a_complete_part_finishes_it() {
    let content = sample_body(BODY_BYTES, 10);
    let server = TestServer::start({
        let content = content.clone();
        move |request, _| serve_file(request, &content, ETAG_ONE)
    });
    let dir = fresh_dir("download_416");
    let job = job(&server, &dir, &content, true);
    std::fs::create_dir_all(job.destination.parent().expect("has a parent")).expect("dir creates");
    std::fs::write(part_of(&job.destination), &content).expect("part writes");
    std::fs::write(
        record_of(&job.destination),
        format!(r#"{{"validator":{ETAG_ONE:?},"total":{BODY_BYTES}}}"#),
    )
    .expect("record writes");
    let (result, _) = run(&job, &settings());
    assert_eq!(result.expect("transfer succeeds"), TransferEnd::Done);
    assert_eq!(
        std::fs::read(&job.destination).expect("file exists"),
        content
    );
    assert_eq!(server.requests().len(), 1);
    assert!(!part_of(&job.destination).exists());
}

#[test]
fn a_missing_file_fails_at_once() {
    let server = TestServer::start(|_, _| Reply::status(404));
    let dir = fresh_dir("download_404");
    let job = job(&server, &dir, b"x", false);
    let (result, _) = run(&job, &settings());
    let error = result.expect_err("404 fails");
    assert!(error.detail.contains("404"));
    assert_eq!(server.requests().len(), 1);
}

#[test]
fn cancel_returns_quickly_and_deletes_the_part() {
    let content = sample_body(BODY_BYTES, 11);
    let server = TestServer::start({
        let content = content.clone();
        move |_, _| Reply::ok(&content).header("ETag", ETAG_ONE).trickle()
    });
    let dir = fresh_dir("download_cancel");
    let job = job(&server, &dir, &content, true);
    let stop = StopFlags::default();
    let started = Instant::now();
    let result = std::thread::scope(|scope| {
        let worker = scope.spawn(|| transfer_file(&job, &settings(), &stop, &mut |_| {}));
        std::thread::sleep(Duration::from_millis(400));
        stop.cancel.store(true, Ordering::Relaxed);
        worker.join().expect("worker joins")
    });
    assert_eq!(
        result.expect("cancel is not a failure"),
        TransferEnd::Cancelled
    );
    assert!(started.elapsed() < Duration::from_secs(2));
    assert!(!part_of(&job.destination).exists());
    assert!(!record_of(&job.destination).exists());
    assert!(!job.destination.exists());
}

#[test]
fn pause_keeps_the_part_and_a_later_call_resumes_it() {
    let content = sample_body(BODY_BYTES, 12);
    let server = TestServer::start({
        let content = content.clone();
        move |request, index| {
            let reply = serve_file(request, &content, ETAG_ONE);
            if index == 0 { reply.trickle() } else { reply }
        }
    });
    let dir = fresh_dir("download_pause");
    let job = job(&server, &dir, &content, true);
    let stop = StopFlags::default();
    let paused = std::thread::scope(|scope| {
        let worker = scope.spawn(|| transfer_file(&job, &settings(), &stop, &mut |_| {}));
        std::thread::sleep(Duration::from_millis(400));
        stop.pause.store(true, Ordering::Relaxed);
        worker.join().expect("worker joins")
    });
    assert_eq!(paused.expect("pause is not a failure"), TransferEnd::Paused);
    let kept = std::fs::metadata(part_of(&job.destination))
        .expect("part is kept")
        .len();
    assert!(kept > 0 && kept < BODY_BYTES as u64);
    assert!(record_of(&job.destination).exists());

    let (result, _) = run(&job, &settings());
    assert_eq!(result.expect("resume succeeds"), TransferEnd::Done);
    assert_eq!(
        std::fs::read(&job.destination).expect("file exists"),
        content
    );
    let requests = server.requests();
    assert_eq!(
        requests[1].range.as_deref(),
        Some(format!("bytes={kept}-").as_str())
    );
}

#[test]
fn a_matching_final_file_is_not_fetched_again() {
    let content = sample_body(BODY_BYTES, 13);
    let server = TestServer::start(|_, _| Reply::status(500));
    let dir = fresh_dir("download_present");
    let job = job(&server, &dir, &content, true);
    std::fs::create_dir_all(job.destination.parent().expect("has a parent")).expect("dir creates");
    std::fs::write(&job.destination, &content).expect("file writes");
    let (result, events) = run(&job, &settings());
    assert_eq!(result.expect("transfer succeeds"), TransferEnd::Done);
    assert!(server.requests().is_empty());
    assert_eq!(
        events.last(),
        Some(&TransferEvent::Bytes(BODY_BYTES as u64))
    );
}

#[test]
fn removing_a_paused_part_deletes_it_and_may_be_repeated() {
    let content = sample_body(BODY_BYTES, 14);
    let server = TestServer::start({
        let content = content.clone();
        move |request, _| serve_file(request, &content, ETAG_ONE).trickle()
    });
    let dir = fresh_dir("download_remove_part");
    let job = job(&server, &dir, &content, true);
    let stop = StopFlags::default();
    let paused = std::thread::scope(|scope| {
        let worker = scope.spawn(|| transfer_file(&job, &settings(), &stop, &mut |_| {}));
        std::thread::sleep(Duration::from_millis(400));
        stop.pause.store(true, Ordering::Relaxed);
        worker.join().expect("worker joins")
    });
    assert_eq!(paused.expect("pause is not a failure"), TransferEnd::Paused);
    assert!(part_of(&job.destination).exists());
    assert!(record_of(&job.destination).exists());

    remove_part(&job.destination);
    assert!(!part_of(&job.destination).exists());
    assert!(!record_of(&job.destination).exists());
    remove_part(&job.destination);
}
