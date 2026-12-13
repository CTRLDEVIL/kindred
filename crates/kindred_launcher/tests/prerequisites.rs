use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Sender};
use std::time::{Duration, Instant};

use kindred_launcher::launcher::Launcher;
use kindred_launcher::prerequisites::{ItemStatus, PrerequisiteStep};
use kindred_launcher_core::GameProfile;
use kindred_launcher_core::prerequisites::{
    Artifact, Payload, Prerequisite, Requirement, STATE_DIR_NAME,
};
use kindred_launcher_core::settings::Settings;
use kindred_launcher_core::steam::GameInstall;
use sha2::{Digest, Sha256};

use crate::one_game::{
    EXTRAS_SOLO_GAME, SOLO_EXTRA_BYTES, SOLO_EXTRA_DESTINATION, SOLO_EXTRA_ID, SOLO_EXTRAS_SUBDIR,
    SOLO_GAME, SoloGame, SoloSession, solo_launcher,
};

const USER_AGENT: &str = "kindred-test/0";
const WAIT_LIMIT_SECONDS: u64 = 20;
const REQUEST_END: &[u8] = b"\r\n\r\n";

fn sha_of(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn fresh_dir(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/test-scratch/kindred_launcher")
        .join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("scratch dir is creatable");
    dir
}

fn serve(routes: Vec<(&'static str, Vec<u8>)>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free port");
    let base = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            answer(stream, &routes);
        }
    });
    base
}

fn serve_stalled_halfway(body: Vec<u8>) -> (String, Sender<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free port");
    let base = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    let (release, released) = mpsc::channel::<()>();
    std::thread::spawn(move || {
        let Ok((mut stream, _)) = listener.accept() else {
            return;
        };
        let mut chunk = [0u8; 1024];
        let _ = stream.read(&mut chunk);
        let head = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        let half = body.len() / 2;
        let _ = stream.write_all(head.as_bytes());
        let _ = stream.write_all(&body[..half]);
        let _ = stream.flush();
        let _ = released.recv_timeout(Duration::from_secs(WAIT_LIMIT_SECONDS));
        let _ = stream.write_all(&body[half..]);
    });
    (base, release)
}

fn answer(mut stream: TcpStream, routes: &[(&'static str, Vec<u8>)]) {
    let mut request = Vec::new();
    let mut chunk = [0u8; 1024];
    while !request.windows(REQUEST_END.len()).any(|w| w == REQUEST_END) {
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => return,
            Ok(read) => request.extend_from_slice(&chunk[..read]),
        }
    }
    let text = String::from_utf8_lossy(&request);
    let path = text.split_whitespace().nth(1).unwrap_or("");
    let body = routes.iter().find(|(route, _)| *route == path);
    let head = match body {
        Some((_, bytes)) => format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            bytes.len()
        ),
        None => {
            "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_owned()
        }
    };
    let _ = stream.write_all(head.as_bytes());
    if let Some((_, bytes)) = body {
        let _ = stream.write_all(bytes);
    }
}

fn prerequisite(
    id: &str,
    requirement: Requirement,
    url: String,
    pinned: &[u8],
    destination: &str,
) -> Prerequisite {
    Prerequisite {
        id: id.to_owned(),
        title: format!("Title of {id}"),
        licence_notice: format!("Licence of {id}"),
        requirement,
        artifact: Artifact {
            url,
            sha256: sha_of(pinned),
            size: Some(pinned.len() as u64),
            payload: Payload::File {
                destination: destination.to_owned(),
            },
        },
    }
}

fn launcher_in(profile: &'static SoloGame, game_dir: &Path) -> Launcher<SoloSession> {
    let mut launcher = solo_launcher();
    launcher.profile = profile;
    launcher.game = Some(GameInstall {
        profile,
        steamapps_dir: game_dir.to_path_buf(),
        game_dir: game_dir.to_path_buf(),
        proton_prefix: None,
    });
    launcher.refresh_prerequisites();
    launcher
}

fn write_file(path: &Path, bytes: &[u8]) {
    std::fs::create_dir_all(path.parent().expect("a parent")).expect("parent is creatable");
    std::fs::write(path, bytes).expect("file is writable");
}

fn run_to_end(step: &mut PrerequisiteStep) -> Vec<String> {
    let mut lines = Vec::new();
    let started = Instant::now();
    while step.busy() {
        assert!(
            started.elapsed() < Duration::from_secs(WAIT_LIMIT_SECONDS),
            "the fetch did not finish"
        );
        lines.extend(step.poll());
        std::thread::sleep(Duration::from_millis(5));
    }
    lines
}

fn status_of(step: &PrerequisiteStep, id: &str) -> ItemStatus {
    step.entries()
        .iter()
        .find(|entry| entry.prerequisite.id == id)
        .expect("entry exists")
        .status
        .clone()
}

#[test]
fn a_fetched_required_item_is_verified_and_placed() {
    let body = b"runtime bytes".to_vec();
    let base_url = serve(vec![("/runtime.bin", body.clone())]);
    let game_dir = fresh_dir("verified");
    let item = prerequisite(
        "runtime",
        Requirement::Required,
        format!("{base_url}/runtime.bin"),
        &body,
        "bin/runtime.bin",
    );
    let mut step = PrerequisiteStep::new(vec![item.clone()], Some(game_dir.clone()));
    assert_eq!(status_of(&step, "runtime"), ItemStatus::Missing);
    assert!(step.can_fetch());
    step.start(USER_AGENT.to_owned(), || {});
    run_to_end(&mut step);
    assert_eq!(status_of(&step, "runtime"), ItemStatus::Verified);
    assert_eq!(
        std::fs::read(game_dir.join("bin/runtime.bin")).unwrap(),
        body
    );
    assert!(step.required_ready());
    assert!(!step.can_fetch());
    let again = PrerequisiteStep::new(vec![item], Some(game_dir));
    assert_eq!(status_of(&again, "runtime"), ItemStatus::Verified);
}

#[test]
fn a_hash_mismatch_is_refused_and_nothing_is_placed() {
    let served = b"tampered bytes".to_vec();
    let pinned = b"the pinned bytes".to_vec();
    let base_url = serve(vec![("/runtime.bin", served)]);
    let game_dir = fresh_dir("mismatch");
    let item = prerequisite(
        "runtime",
        Requirement::Required,
        format!("{base_url}/runtime.bin"),
        &pinned,
        "bin/runtime.bin",
    );
    let mut step = PrerequisiteStep::new(vec![item], Some(game_dir.clone()));
    step.start(USER_AGENT.to_owned(), || {});
    let lines = run_to_end(&mut step);
    assert!(matches!(status_of(&step, "runtime"), ItemStatus::Failed(_)));
    assert!(
        lines
            .iter()
            .any(|line| line.contains("does not match its pinned hash"))
    );
    assert!(!game_dir.join("bin/runtime.bin").exists());
    assert!(!step.required_ready());
    let leftovers = std::fs::read_dir(game_dir.join(STATE_DIR_NAME))
        .map(|entries| entries.flatten().count())
        .unwrap_or(0);
    assert_eq!(leftovers, 0);
}

#[test]
fn an_opt_in_item_is_skipped_until_it_is_included() {
    let required = b"required bytes".to_vec();
    let optional = b"optional bytes".to_vec();
    let base_url = serve(vec![
        ("/required.bin", required.clone()),
        ("/optional.bin", optional.clone()),
    ]);
    let game_dir = fresh_dir("opt_in");
    let items = vec![
        prerequisite(
            "required",
            Requirement::Required,
            format!("{base_url}/required.bin"),
            &required,
            "required.bin",
        ),
        prerequisite(
            "optional",
            Requirement::OptIn,
            format!("{base_url}/optional.bin"),
            &optional,
            "optional.bin",
        ),
    ];
    let mut step = PrerequisiteStep::new(items, Some(game_dir.clone()));
    assert!(step.entries()[0].wanted);
    assert!(!step.entries()[1].wanted);
    step.start(USER_AGENT.to_owned(), || {});
    run_to_end(&mut step);
    assert_eq!(status_of(&step, "required"), ItemStatus::Verified);
    assert_eq!(status_of(&step, "optional"), ItemStatus::Missing);
    assert!(!game_dir.join("optional.bin").exists());
    assert!(step.required_ready());
    assert!(!step.can_fetch());
    step.set_wanted("optional", true);
    assert!(step.can_fetch());
    step.start(USER_AGENT.to_owned(), || {});
    run_to_end(&mut step);
    assert_eq!(status_of(&step, "optional"), ItemStatus::Verified);
    assert_eq!(
        std::fs::read(game_dir.join("optional.bin")).unwrap(),
        optional
    );
}

#[test]
fn cancel_stops_a_running_fetch_and_leaves_the_item_missing() {
    let body = vec![7u8; 256 * 1024];
    let (base_url, release) = serve_stalled_halfway(body.clone());
    let game_dir = fresh_dir("cancel");
    let item = prerequisite(
        "big",
        Requirement::Required,
        format!("{base_url}/big.bin"),
        &body,
        "big.bin",
    );
    let mut step = PrerequisiteStep::new(vec![item], Some(game_dir.clone()));
    step.start(USER_AGENT.to_owned(), || {});
    let started = Instant::now();
    while !matches!(
        status_of(&step, "big"),
        ItemStatus::Downloading { done, .. } if done > 0
    ) {
        assert!(
            started.elapsed() < Duration::from_secs(WAIT_LIMIT_SECONDS),
            "the download never started"
        );
        step.poll();
        std::thread::sleep(Duration::from_millis(5));
    }
    step.cancel();
    release.send(()).unwrap();
    run_to_end(&mut step);
    assert_eq!(status_of(&step, "big"), ItemStatus::Missing);
    assert!(!game_dir.join("big.bin").exists());
    assert!(!step.required_ready());
}

#[test]
fn a_game_without_a_manifest_shows_no_step() {
    let launcher = solo_launcher();
    assert!(launcher.prerequisites.is_empty());
    assert!(PrerequisiteStep::default().is_empty());
}

#[test]
fn prerequisites_install_into_the_game_folder_by_default() {
    let game_dir = fresh_dir("default_dir");
    assert_eq!(
        SOLO_GAME.prerequisites_dir(&game_dir, &Settings::default()),
        game_dir
    );
    let launcher = launcher_in(&SOLO_GAME, &game_dir);
    let context = launcher.setup_context().expect("a setup context");
    assert_eq!(context.prerequisites_dir, game_dir);
}

#[test]
fn a_profile_can_choose_its_own_prerequisites_folder() {
    let game_dir = fresh_dir("own_dir");
    let chosen = game_dir.join(SOLO_EXTRAS_SUBDIR);
    write_file(&game_dir.join(SOLO_EXTRA_DESTINATION), SOLO_EXTRA_BYTES);
    let mut launcher = launcher_in(&EXTRAS_SOLO_GAME, &game_dir);
    assert_eq!(
        launcher
            .setup_context()
            .expect("a setup context")
            .prerequisites_dir,
        chosen
    );
    assert_eq!(
        status_of(&launcher.prerequisites, SOLO_EXTRA_ID),
        ItemStatus::Missing
    );
    write_file(&chosen.join(SOLO_EXTRA_DESTINATION), SOLO_EXTRA_BYTES);
    launcher.refresh_prerequisites();
    assert_eq!(
        status_of(&launcher.prerequisites, SOLO_EXTRA_ID),
        ItemStatus::Verified
    );
    assert!(!game_dir.join(STATE_DIR_NAME).exists());
    assert!(chosen.join(STATE_DIR_NAME).is_dir());
}
