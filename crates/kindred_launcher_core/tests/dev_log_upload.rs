use std::io::{Cursor, Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::thread;
use std::time::{Duration, SystemTime};

use kindred_launcher_core::log_upload::{
    DEV_LOG_HEADER_APP, DEV_LOG_HEADER_OS, DEV_LOG_HEADER_TIMESTAMP, DEV_LOG_HEADER_TRIGGER,
    DEV_LOG_LIVE_LAUNCHER_ARCHIVE_NAME, DEV_LOG_META_NAME, DevLogMeta, UPLOAD_TOKEN_HEADER,
    collect_dev_log_files, detect_os_info, detect_wine_proton_from_env, dev_log_upload_enabled,
    dev_logs_signature, dev_logs_url, format_os_summary, pack_dev_log_bundle,
    parse_os_release_pretty_name, post_dev_logs,
};
use kindred_launcher_core::send_logs::ExtraPath;
use kindred_launcher_core::update::Channel;

use crate::scratch::fresh_dir;

fn write(dir: &Path, name: &str, bytes: &[u8]) {
    let path = dir.join(name);
    std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    std::fs::write(path, bytes).expect("write");
}

fn sample_meta() -> DevLogMeta {
    DevLogMeta {
        timestamp_utc: "2026-12-21T22:30:00Z".to_owned(),
        timestamp_epoch: 1_797_892_200,
        app: "Example App".to_owned(),
        app_id: "example".to_owned(),
        game: "sample".to_owned(),
        version: "dev abc1234".to_owned(),
        build_commit: "abc1234".to_owned(),
        trigger: "session_exit".to_owned(),
        install_id: "0123456789abcdef0123456789abcdef".to_owned(),
        player_name: "Player".to_owned(),
        launcher_started_utc: "2026-12-21T22:25:00Z".to_owned(),
        os: "linux x86_64 (Test OS)".to_owned(),
        os_family: "linux".to_owned(),
        os_arch: "x86_64".to_owned(),
        os_version: Some("Test OS".to_owned()),
        wine_proton: None,
        included: Vec::new(),
        skipped: Vec::new(),
    }
}

#[test]
fn dev_logs_url_derives_endpoint_from_update_url() {
    assert_eq!(
        dev_logs_url("https://example.org/dev/manifest.json").as_deref(),
        Some("https://example.org/dev/logs")
    );
    assert_eq!(
        dev_logs_url("https://example.org/dev/").as_deref(),
        Some("https://example.org/dev/logs")
    );
    assert_eq!(
        dev_logs_url("https://example.org/manifest.json?v=1").as_deref(),
        Some("https://example.org/logs")
    );
    assert_eq!(
        dev_logs_url("http://127.0.0.1:8089/dev/manifest.json").as_deref(),
        Some("http://127.0.0.1:8089/dev/logs")
    );
    assert_eq!(dev_logs_url("ftp://example.org/dev/manifest.json"), None);
    assert_eq!(dev_logs_url("https:///dev/manifest.json"), None);
    assert_eq!(dev_logs_url(""), None);
}

#[test]
fn dev_log_upload_enabled_requires_dev_build_feature_channel_and_url() {
    let url = Some("https://example.org/dev/manifest.json");
    assert!(dev_log_upload_enabled(true, true, Channel::Dev, url));
    assert!(!dev_log_upload_enabled(false, true, Channel::Dev, url));
    assert!(!dev_log_upload_enabled(true, false, Channel::Dev, url));
    assert!(!dev_log_upload_enabled(true, true, Channel::Release, url));
    assert!(!dev_log_upload_enabled(true, true, Channel::Dev, None));
    assert!(!dev_log_upload_enabled(
        true,
        true,
        Channel::Dev,
        Some("ftp://bad/manifest.json")
    ));
}

#[test]
fn os_info_helpers_parse_release_and_detect_compat() {
    let os_release = "NAME=\"Arch Linux\"\nPRETTY_NAME=\"Arch Linux Rolling\"\nID=arch\n";
    assert_eq!(
        parse_os_release_pretty_name(os_release).as_deref(),
        Some("Arch Linux Rolling")
    );
    assert_eq!(parse_os_release_pretty_name("NAME=none\n"), None);

    let proton = detect_wine_proton_from_env(
        |k| (k == "STEAM_COMPAT_PROTON_PATH").then(|| "/steam/GE-Proton9-20".to_owned()),
        false,
    );
    assert_eq!(proton.as_deref(), Some("Proton (GE-Proton9-20)"));
    assert_eq!(
        detect_wine_proton_from_env(|_| None, true).as_deref(),
        Some("Wine")
    );
    assert_eq!(detect_wine_proton_from_env(|_| None, false), None);

    assert_eq!(
        format_os_summary("linux", "x86_64", Some("Arch Linux"), Some("Proton 9.0")),
        "linux x86_64 (Arch Linux, Proton 9.0)"
    );
    let current = detect_os_info();
    assert_eq!(current.family, std::env::consts::OS);
    assert_eq!(current.arch, std::env::consts::ARCH);
    assert!(!current.summary.is_empty());
}

#[test]
fn collects_all_logs_recursive_extras_and_deduplicates() {
    let root = fresh_dir("dev_log_collect");
    let logs = root.join("logs");
    let runtime = root.join("runtime");
    let data = runtime.join("data");
    write(&logs, "launcher.log", b"live");
    write(&logs, "launcher.log.1", b"prev");
    write(&logs, "launcher.log.lock", b"lock");
    write(&logs, "logs-sent.txt", b"123");
    write(&logs, "app.log", b"game");
    write(&runtime, "runtime.log", b"rt");
    write(&runtime, "runtime.previous.log", b"rt-prev");
    write(&data, "save.bin", b"save");
    write(&data, "nested/crashes.log", b"crash");

    let extras = vec![
        ExtraPath::all_matching("runtime", runtime.join("runtime.log")),
        ExtraPath::all_matching("runtime", runtime.join("*.log")),
        ExtraPath::recursive_matching("data", data.clone(), "*.log"),
    ];
    let (files, _skipped) = collect_dev_log_files(Some(&logs), &extras, &["logs-sent.txt"]);
    let names: Vec<&str> = files.iter().map(|file| file.archive_name.as_str()).collect();
    assert!(names.contains(&"logs/launcher.log"));
    assert!(names.contains(&"logs/launcher.log.1"));
    assert!(names.contains(&"logs/app.log"));
    assert!(names.contains(&"runtime/runtime.log"));
    assert!(names.contains(&"runtime/runtime.previous.log"));
    assert!(names.contains(&"data/nested/crashes.log"));
    assert!(!names.iter().any(|name| name.contains("lock")));
    assert!(!names.iter().any(|name| name.contains("logs-sent")));
    assert!(!names.iter().any(|name| name.contains("save.bin")));
    assert_eq!(
        names
            .iter()
            .filter(|name| **name == "runtime/runtime.log")
            .count(),
        1
    );
}

#[test]
fn signature_ignores_live_launcher_log_and_tracks_changes() {
    let root = fresh_dir("dev_log_sig");
    let logs = root.join("logs");
    write(&logs, "launcher.log", b"header");
    let (only_live, _) = collect_dev_log_files(Some(&logs), &[], &[]);
    assert_eq!(
        dev_logs_signature(&only_live, &[DEV_LOG_LIVE_LAUNCHER_ARCHIVE_NAME]),
        ""
    );

    write(&logs, "app.log", b"line1");
    let (with_app, _) = collect_dev_log_files(Some(&logs), &[], &[]);
    let first = dev_logs_signature(&with_app, &[DEV_LOG_LIVE_LAUNCHER_ARCHIVE_NAME]);
    assert!(!first.is_empty());

    write(&logs, "launcher.log", b"header\nmore live lines");
    let (live_changed, _) = collect_dev_log_files(Some(&logs), &[], &[]);
    assert_eq!(
        dev_logs_signature(&live_changed, &[DEV_LOG_LIVE_LAUNCHER_ARCHIVE_NAME]),
        first
    );

    write(&logs, "app.log", b"line1\nline2");
    let file = std::fs::File::options()
        .write(true)
        .open(logs.join("app.log"))
        .expect("open");
    file.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(2_000_000_000))
        .expect("mtime");
    let (app_changed, _) = collect_dev_log_files(Some(&logs), &[], &[]);
    assert_ne!(
        dev_logs_signature(&app_changed, &[DEV_LOG_LIVE_LAUNCHER_ARCHIVE_NAME]),
        first
    );
}

#[test]
fn pack_dev_log_bundle_truncates_and_writes_meta_json() {
    let root = fresh_dir("dev_log_pack");
    let logs = root.join("logs");
    write(&logs, "big.log", b"0123456789ABCDEF");
    write(&logs, "extra.log", b"extra");
    let (files, skipped) = collect_dev_log_files(Some(&logs), &[], &[]);
    let (zip_bytes, final_meta) =
        pack_dev_log_bundle(&sample_meta(), &files, &skipped, 8, 12).expect("pack");

    assert_eq!(final_meta.included.len(), 1);
    assert_eq!(final_meta.included[0].name, "logs/big.log");
    assert_eq!(final_meta.included[0].size_bytes, 16);
    assert_eq!(final_meta.included[0].kept_bytes, 8);
    assert!(final_meta.included[0].truncated);
    assert_eq!(final_meta.skipped.len(), 1);
    assert_eq!(final_meta.skipped[0].name, "logs/extra.log");

    let mut archive = zip::ZipArchive::new(Cursor::new(&zip_bytes)).expect("zip");
    let mut big = String::new();
    archive
        .by_name("logs/big.log")
        .expect("big")
        .read_to_string(&mut big)
        .expect("read");
    assert_eq!(big, "89ABCDEF");

    let mut meta_text = String::new();
    archive
        .by_name(DEV_LOG_META_NAME)
        .expect("meta")
        .read_to_string(&mut meta_text)
        .expect("read meta");
    let parsed: DevLogMeta = serde_json::from_str(&meta_text).expect("valid meta json");
    assert_eq!(parsed.timestamp_utc, "2026-12-21T22:30:00Z");
    assert_eq!(parsed.os_family, "linux");
    assert_eq!(parsed.trigger, "session_exit");
}

#[test]
fn post_dev_logs_sends_zip_and_metadata_headers() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("addr");
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let mut buf = Vec::new();
        let mut tmp = [0_u8; 4096];
        let header_end = loop {
            let n = stream.read(&mut tmp).expect("read");
            assert!(n > 0);
            buf.extend_from_slice(&tmp[..n]);
            if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                break pos + 4;
            }
        };
        let headers = String::from_utf8_lossy(&buf[..header_end]).into_owned();
        let content_length: usize = headers
            .lines()
            .find_map(|line| {
                let (name, value) = line.split_once(':')?;
                name.eq_ignore_ascii_case("content-length")
                    .then(|| value.trim().parse().ok())
                    .flatten()
            })
            .expect("content-length");
        while buf.len() - header_end < content_length {
            let n = stream.read(&mut tmp).expect("read body");
            if n == 0 {
                break;
            }
            buf.extend_from_slice(&tmp[..n]);
        }
        let body = buf[header_end..header_end + content_length].to_vec();
        let response_body = r#"{"ok":true,"id":"20261221T223000Z_linux_abcd1234"}"#;
        let response = format!(
            "HTTP/1.1 201 Created\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            response_body.len(),
            response_body
        );
        stream.write_all(response.as_bytes()).expect("write");
        (headers, body)
    });

    let url = format!("http://{addr}/dev/logs");
    let meta = sample_meta();
    let payload = b"PK\x03\x04fake-zip";
    let id = post_dev_logs(&url, "example-launcher/0.1.0 (linux)", Some("tok123"), &meta, payload)
        .expect("post succeeds");
    assert_eq!(id, "20261221T223000Z_linux_abcd1234");

    let (headers, body) = server.join().expect("server thread");
    assert!(headers.starts_with("POST /dev/logs HTTP/1.1"));
    let lower = headers.to_ascii_lowercase();
    assert!(lower.contains("user-agent: example-launcher/0.1.0 (linux)"));
    assert!(lower.contains(&format!("{}: example", DEV_LOG_HEADER_APP.to_ascii_lowercase())));
    assert!(lower.contains(&format!("{}: linux", DEV_LOG_HEADER_OS.to_ascii_lowercase())));
    assert!(lower.contains(&format!(
        "{}: 2026-12-21t22:30:00z",
        DEV_LOG_HEADER_TIMESTAMP.to_ascii_lowercase()
    )));
    assert!(lower.contains(&format!(
        "{}: session_exit",
        DEV_LOG_HEADER_TRIGGER.to_ascii_lowercase()
    )));
    assert!(lower.contains(&format!("{}: tok123", UPLOAD_TOKEN_HEADER.to_ascii_lowercase())));
    assert!(lower.contains("content-type: application/zip"));
    assert_eq!(body, payload);
}
