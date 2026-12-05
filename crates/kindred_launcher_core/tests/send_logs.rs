use std::io::{Cursor, Read};
use std::path::Path;
use std::time::{Duration, SystemTime};

use kindred_launcher_core::send_logs::{
    ExtraPath, PackInputs, SEND_LOGS_ARGUMENT, SEND_LOGS_FILE_CAP_BYTES, SEND_LOGS_MANIFEST_NAME,
    SEND_LOGS_TOTAL_CAP_BYTES, SendLogsSpec, pack_send_logs, send_logs_file_name, send_logs_id,
    send_logs_offered, send_logs_requested, send_logs_url, wildcard_match,
};

use crate::scratch::fresh_dir;

fn write(dir: &Path, name: &str, bytes: &[u8]) {
    let path = dir.join(name);
    std::fs::create_dir_all(path.parent().expect("has a parent")).expect("dir is creatable");
    std::fs::write(path, bytes).expect("file is writable");
}

fn inputs(logs: &Path, config: &Path) -> PackInputs {
    PackInputs {
        logs_dir: Some(logs.to_path_buf()),
        config_dir: Some(config.to_path_buf()),
        data_dir: None,
        extras: Vec::new(),
        info: vec![("os".to_owned(), "linux".to_owned())],
    }
}

fn entries(zip: &[u8]) -> Vec<(String, Vec<u8>)> {
    let mut archive = zip::ZipArchive::new(Cursor::new(zip)).expect("a zip");
    (0..archive.len())
        .map(|index| {
            let mut file = archive.by_index(index).expect("an entry");
            let mut bytes = Vec::new();
            file.read_to_end(&mut bytes).expect("readable");
            (file.name().to_owned(), bytes)
        })
        .collect()
}

fn names(zip: &[u8]) -> Vec<String> {
    entries(zip).into_iter().map(|(name, _)| name).collect()
}

#[test]
fn the_zip_holds_rotated_logs_and_skips_key_files_and_the_manifest_says_so() {
    let root = fresh_dir("send_logs_basic");
    let logs = root.join("logs");
    let config = root.join("config");
    write(&logs, "launcher.log", b"now");
    write(&logs, "launcher.log.1", b"before");
    write(&logs, "launcher.log.lock", b"");
    write(&config, "launcher.toml", b"name = 1");
    write(&config, "identity.key", b"top secret");
    write(&config, "session_token.txt", b"abc");
    write(&config, "cert.pem", b"abc");
    write(&config, "dinput8.dll", b"MZ");
    write(&config, "launcher/app_binary", b"\x7fELF....");
    let packed = pack_send_logs(&inputs(&logs, &config)).expect("packs");
    let held = names(&packed.zip);
    for wanted in [
        "logs/launcher.log",
        "logs/launcher.log.1",
        "config/launcher.toml",
        SEND_LOGS_MANIFEST_NAME,
    ] {
        assert!(
            held.iter().any(|name| name == wanted),
            "{wanted} in {held:?}"
        );
    }
    for unwanted in [
        "identity.key",
        "session_token.txt",
        "cert.pem",
        "dinput8.dll",
    ] {
        assert!(!held.iter().any(|name| name.ends_with(unwanted)));
        assert!(packed.manifest.contains(unwanted), "{unwanted} is listed");
    }
    assert!(packed.manifest.contains("secret name"));
    assert!(packed.manifest.contains("os: linux"));
    assert!(!packed.manifest.contains("top secret"));
    assert!(
        !entries(&packed.zip)
            .iter()
            .any(|(_, bytes)| bytes == b"top secret")
    );
}

#[test]
fn a_file_over_the_cap_keeps_its_newest_tail() {
    let root = fresh_dir("send_logs_file_cap");
    let logs = root.join("logs");
    let config = root.join("config");
    let cap = usize::try_from(SEND_LOGS_FILE_CAP_BYTES).expect("fits");
    let mut big = vec![b'a'; 4096];
    big.extend(vec![b'b'; cap]);
    write(&logs, "big.log", &big);
    let packed = pack_send_logs(&inputs(&logs, &config)).expect("packs");
    let (_, kept) = entries(&packed.zip)
        .into_iter()
        .find(|(name, _)| name == "logs/big.log")
        .expect("kept");
    assert_eq!(kept.len(), cap);
    assert!(kept.iter().all(|byte| *byte == b'b'));
    assert!(packed.manifest.contains("tail of"));
}

#[test]
fn files_past_the_total_cap_are_skipped_and_listed() {
    let root = fresh_dir("send_logs_total_cap");
    let logs = root.join("logs");
    let config = root.join("config");
    let cap = usize::try_from(SEND_LOGS_FILE_CAP_BYTES).expect("fits");
    let files =
        usize::try_from(SEND_LOGS_TOTAL_CAP_BYTES / SEND_LOGS_FILE_CAP_BYTES).expect("fits") + 1;
    for index in 0..files {
        write(&logs, &format!("part{index}.log"), &vec![b'x'; cap]);
    }
    let packed = pack_send_logs(&inputs(&logs, &config)).expect("packs");
    let kept: u64 = entries(&packed.zip)
        .iter()
        .filter(|(name, _)| name.starts_with("logs/"))
        .map(|(_, bytes)| bytes.len() as u64)
        .sum();
    assert!(kept <= SEND_LOGS_TOTAL_CAP_BYTES);
    assert_eq!(packed.skipped.len(), 1);
    assert!(packed.manifest.contains("over the total size cap"));
}

#[test]
fn extras_take_the_newest_matches_of_a_glob() {
    let root = fresh_dir("send_logs_extras");
    let extra = root.join("dumps");
    for (index, name) in ["a.dmp", "b.dmp", "c.dmp", "note.txt"].iter().enumerate() {
        write(&extra, name, b"dump");
        let file = std::fs::File::options()
            .write(true)
            .open(extra.join(name))
            .expect("opens");
        file.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(1000 + index as u64))
            .expect("sets the time");
    }
    let mut pack = inputs(&root.join("none"), &root.join("none"));
    pack.extras = vec![ExtraPath::newest_matching(
        "crash-dumps",
        extra.join("*.dmp"),
        2,
    )];
    let packed = pack_send_logs(&pack).expect("packs");
    let held = names(&packed.zip);
    assert!(held.contains(&"crash-dumps/c.dmp".to_owned()));
    assert!(held.contains(&"crash-dumps/b.dmp".to_owned()));
    assert!(!held.contains(&"crash-dumps/a.dmp".to_owned()));
    assert!(!held.iter().any(|name| name.ends_with("note.txt")));
    assert!(packed.manifest.contains("crash-dumps/a.dmp"));
}

#[test]
fn wildcards_match_a_case_blind_pattern() {
    assert!(wildcard_match("*.cfg", "Base.CFG"));
    assert!(wildcard_match(
        "dishonored_launcher*.dmp",
        "dishonored_launcher.exe.1.dmp"
    ));
    assert!(!wildcard_match("*.cfg", "base.cfgx"));
    assert!(wildcard_match("*", ""));
}

#[test]
fn the_file_name_is_stamp_player_version_and_four_hex() {
    let name = send_logs_file_name("20261130-101500", "Ayla The/Bold", "u1-dev.84", "ab12cdef");
    assert_eq!(name, "20261130-101500-Ayla-The-Bold-u1-dev.84-ab12.zip");
    assert_eq!(
        send_logs_id(&name),
        "20261130-101500-Ayla-The-Bold-u1-dev.84-ab12"
    );
    let odd = send_logs_file_name("20261130-101500", "../..", "", "zz9f");
    assert_eq!(odd, "20261130-101500-player-dev-9f.zip");
    assert!(!odd.contains(".."));
}

#[test]
fn the_url_is_the_base_then_the_app_then_the_file() {
    assert_eq!(
        send_logs_url(
            "https://example.org/log-uploads/",
            "dishonoredtogether",
            "x.zip"
        ),
        "https://example.org/log-uploads/dishonoredtogether/x.zip"
    );
}

#[test]
fn a_non_dev_build_offers_no_button_and_no_flag() {
    let spec = SendLogsSpec {
        url: "https://example.org/log-uploads",
        key: Some("abc"),
        extra_paths: Vec::new(),
    };
    let flag = vec![SEND_LOGS_ARGUMENT.to_owned()];
    assert!(send_logs_offered(true, Some(&spec)));
    assert!(send_logs_requested(&flag, true));
    assert!(!send_logs_offered(false, Some(&spec)));
    assert!(!send_logs_requested(
        &flag,
        send_logs_offered(false, Some(&spec))
    ));
    let keyless = SendLogsSpec {
        key: None,
        ..spec.clone()
    };
    assert!(!send_logs_offered(true, Some(&keyless)));
    let blank = SendLogsSpec {
        key: Some("  "),
        ..spec
    };
    assert!(!send_logs_offered(true, Some(&blank)));
    assert!(!send_logs_offered(true, None));
    assert!(!send_logs_requested(&[], true));
}
