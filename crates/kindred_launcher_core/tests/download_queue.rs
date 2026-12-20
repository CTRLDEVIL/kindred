use std::path::Path;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use kindred_launcher_core::download::{
    DownloadQueue, FileJob, FileState, QueueEvent, TransferSettings,
};

use crate::download_support::{Reply, TestServer, sample_body, serve_file, sha_of};
use crate::scratch::fresh_dir;

const FILE_BYTES: usize = 10_000;
const FILE_COUNT: usize = 5;
const ETAG: &str = "\"q\"";

fn settings() -> TransferSettings {
    let mut settings = TransferSettings::new("kindred-tests");
    settings.retry_min_delay = Duration::from_millis(10);
    settings.retry_max_delay = Duration::from_millis(40);
    settings
}

fn body_of(index: usize, length: usize) -> Vec<u8> {
    sample_body(length, index)
}

fn jobs(server: &TestServer, dir: &Path, length: usize, with_sum: bool) -> Vec<FileJob> {
    (0..FILE_COUNT)
        .map(|index| {
            let content = body_of(index, length);
            FileJob {
                name: format!("f{index}.bin"),
                url: server.url(&format!("f{index}.bin")),
                destination: dir.join(format!("f{index}.bin")),
                size: Some(length as u64),
                sha256: with_sum.then(|| sha_of(&content)),
            }
        })
        .collect()
}

fn serving(length: usize, trickle: bool) -> TestServer {
    TestServer::start(move |request, _| {
        let index: usize = request
            .path
            .trim_start_matches('f')
            .trim_end_matches(".bin")
            .parse()
            .expect("path names a file index");
        let reply = serve_file(request, &body_of(index, length), ETAG);
        if trickle { reply.trickle() } else { reply }
    })
}

fn collect(receiver: &mpsc::Receiver<QueueEvent>) -> Vec<QueueEvent> {
    let mut events = Vec::new();
    loop {
        let event = receiver
            .recv_timeout(Duration::from_secs(20))
            .expect("the queue ends");
        let end = matches!(event, QueueEvent::End { .. });
        events.push(event);
        if end {
            return events;
        }
    }
}

fn states_of(events: &[QueueEvent], wanted: usize) -> Vec<FileState> {
    events
        .iter()
        .filter_map(|event| match event {
            QueueEvent::State { index, state } if *index == wanted => Some(state.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn five_files_with_two_at_once_never_open_more_than_two_and_all_finish() {
    let server = serving(FILE_BYTES, true);
    let dir = fresh_dir("queue_limit");
    let (sender, receiver) = mpsc::channel();
    let queue = DownloadQueue::start(jobs(&server, &dir, FILE_BYTES, true), settings(), 2, sender);
    let events = collect(&receiver);
    queue.wait();
    assert_eq!(events.last(), Some(&QueueEvent::End { failed: 0 }));
    for index in 0..FILE_COUNT {
        assert_eq!(
            std::fs::read(dir.join(format!("f{index}.bin"))).expect("file exists"),
            body_of(index, FILE_BYTES)
        );
    }
    assert_eq!(server.peak_open(), 2);
}

#[test]
fn each_files_states_arrive_in_order_and_bytes_never_go_back() {
    let server = serving(FILE_BYTES, false);
    let dir = fresh_dir("queue_order");
    let (sender, receiver) = mpsc::channel();
    let queue = DownloadQueue::start(jobs(&server, &dir, FILE_BYTES, true), settings(), 3, sender);
    let events = collect(&receiver);
    queue.wait();
    for index in 0..FILE_COUNT {
        let mut states = states_of(&events, index);
        states.dedup();
        assert_eq!(
            states,
            [
                FileState::Waiting,
                FileState::Downloading,
                FileState::Checking,
                FileState::Done
            ]
        );
        let bytes: Vec<u64> = events
            .iter()
            .filter_map(|event| match event {
                QueueEvent::Bytes { index: at, done } if *at == index => Some(*done),
                _ => None,
            })
            .collect();
        assert!(bytes.windows(2).all(|pair| pair[0] <= pair[1]));
        assert_eq!(bytes.last(), Some(&(FILE_BYTES as u64)));
    }
}

#[test]
fn a_file_without_a_sum_skips_checking() {
    let server = serving(FILE_BYTES, false);
    let dir = fresh_dir("queue_no_sum");
    let (sender, receiver) = mpsc::channel();
    let queue = DownloadQueue::start(
        jobs(&server, &dir, FILE_BYTES, false),
        settings(),
        3,
        sender,
    );
    let events = collect(&receiver);
    queue.wait();
    let mut states = states_of(&events, 0);
    states.dedup();
    assert_eq!(
        states,
        [FileState::Waiting, FileState::Downloading, FileState::Done]
    );
}

#[test]
fn one_failing_file_leaves_the_others_done_and_the_end_reports_it() {
    let server = TestServer::start(|request, _| {
        if request.path == "f2.bin" {
            Reply::status(404)
        } else {
            let index: usize = request.path[1..2].parse().expect("index");
            serve_file(request, &body_of(index, FILE_BYTES), ETAG)
        }
    });
    let dir = fresh_dir("queue_failure");
    let (sender, receiver) = mpsc::channel();
    let queue = DownloadQueue::start(jobs(&server, &dir, FILE_BYTES, true), settings(), 2, sender);
    let events = collect(&receiver);
    queue.wait();
    assert_eq!(events.last(), Some(&QueueEvent::End { failed: 1 }));
    assert!(matches!(
        states_of(&events, 2).last(),
        Some(FileState::Failed(_))
    ));
    for index in [0, 1, 3, 4] {
        assert_eq!(states_of(&events, index).last(), Some(&FileState::Done));
    }
}

#[test]
fn cancel_stops_every_worker_within_two_seconds() {
    let big = 300_000;
    let server = serving(big, true);
    let dir = fresh_dir("queue_cancel");
    let (sender, receiver) = mpsc::channel();
    let queue = DownloadQueue::start(jobs(&server, &dir, big, true), settings(), 3, sender);
    std::thread::sleep(Duration::from_millis(400));
    let started = Instant::now();
    queue.cancel();
    queue.wait();
    assert!(started.elapsed() < Duration::from_secs(2));
    let events = collect(&receiver);
    assert_eq!(events.last(), Some(&QueueEvent::End { failed: 0 }));
    for index in 0..FILE_COUNT {
        assert_eq!(
            states_of(&events, index).last(),
            Some(&FileState::Cancelled)
        );
        assert!(!dir.join(format!("f{index}.bin")).exists());
        assert!(!dir.join(format!("f{index}.bin.part")).exists());
    }
}

#[test]
fn pause_keeps_started_parts_and_leaves_unstarted_files_waiting() {
    let big = 300_000;
    let server = serving(big, true);
    let dir = fresh_dir("queue_pause");
    let (sender, receiver) = mpsc::channel();
    let queue = DownloadQueue::start(jobs(&server, &dir, big, true), settings(), 2, sender);
    std::thread::sleep(Duration::from_millis(400));
    queue.pause();
    queue.wait();
    let events = collect(&receiver);
    assert_eq!(states_of(&events, 0).last(), Some(&FileState::Paused));
    assert_eq!(states_of(&events, 4).last(), Some(&FileState::Waiting));
    assert!(dir.join("f0.bin.part").exists());
}

#[test]
fn cancel_during_a_stalled_read_returns_at_once_and_the_queue_ends_by_the_stall_timeout() {
    let length = 100_000;
    let server = TestServer::start(move |request, _| {
        serve_file(request, &body_of(0, length), ETAG).stall_after(20_000, Duration::from_secs(5))
    });
    let dir = fresh_dir("queue_cancel_stalled");
    let mut stalling = settings();
    stalling.stall_timeout = Duration::from_millis(600);
    let (sender, receiver) = mpsc::channel();
    let queue = DownloadQueue::start(
        jobs(&server, &dir, length, false)
            .into_iter()
            .take(1)
            .collect(),
        stalling.clone(),
        1,
        sender,
    );
    std::thread::sleep(Duration::from_millis(300));
    let cancelled_at = Instant::now();
    queue.cancel();
    assert!(cancelled_at.elapsed() < Duration::from_secs(1));
    queue.wait();
    assert!(cancelled_at.elapsed() < stalling.stall_timeout + Duration::from_secs(1));
    let events = collect(&receiver);
    assert_eq!(states_of(&events, 0).last(), Some(&FileState::Cancelled));
    assert!(!dir.join("f0.bin.part").exists());
    assert!(!dir.join("f0.bin.part.json").exists());
}
