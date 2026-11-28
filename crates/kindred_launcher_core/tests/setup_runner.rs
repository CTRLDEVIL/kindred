use std::sync::mpsc::Receiver;
use std::time::Duration;

use kindred_launcher_core::GameProfile;
use kindred_launcher_core::prerequisites::{Artifact, Payload, Prerequisite, Requirement};
use kindred_launcher_core::settings::Settings;
use kindred_launcher_core::setup::{
    ExpectedFile, PrerequisitesSpec, ReleaseSpec, SetupEvent, SetupOutcome, SetupRunner,
    SetupState, SetupStep, VerifySpec,
};

use crate::made_up_game::MADE_UP_GAME;
use crate::scratch::fresh_dir;
use crate::setup_support::{
    TEST_PLATFORM, command_spec, context_in, public_key_hex, serve, sha_of, write_signed_release,
};

const KEY_BYTES: &[u8] = b"game key file";
const DLL_BYTES: &[u8] = b"streamline dll";
const BINARY: &[u8] = b"victory binary";

fn verify_step() -> SetupStep {
    SetupStep::VerifyGameFiles(VerifySpec {
        id: "verify".to_owned(),
        title: "Check the game".to_owned(),
        version: "1.0".to_owned(),
        files: vec![ExpectedFile {
            path: "game.exe".to_owned(),
            size: KEY_BYTES.len() as u64,
            sha256: Some(sha_of(KEY_BYTES)),
        }],
    })
}

fn prerequisites_step(base_url: &str) -> SetupStep {
    SetupStep::FetchPrerequisites(PrerequisitesSpec {
        id: "prereqs".to_owned(),
        title: "Fetch prerequisites".to_owned(),
        prerequisites: vec![Prerequisite {
            id: "streamline".to_owned(),
            title: "Streamline".to_owned(),
            licence_notice: "NVIDIA licence".to_owned(),
            requirement: Requirement::Required,
            artifact: Artifact {
                url: format!("{base_url}/streamline.dll"),
                sha256: sha_of(DLL_BYTES),
                size: Some(DLL_BYTES.len() as u64),
                payload: Payload::File {
                    destination: "sl.interposer.dll".to_owned(),
                },
            },
        }],
    })
}

fn release_step(base_url: &str) -> SetupStep {
    SetupStep::InstallRelease(ReleaseSpec {
        id: "release".to_owned(),
        title: "Install Victory".to_owned(),
        manifest_url: format!("{base_url}/release/manifest.json"),
        public_key_hex: public_key_hex(7),
        platform: TEST_PLATFORM.to_owned(),
        install_dir: "victory".to_owned(),
        unpack_zip_binaries: false,
    })
}

fn command_step(id: &str, args: &[&str]) -> SetupStep {
    SetupStep::RunCommand(command_spec(id, args))
}

fn collect_until_finished(events: &Receiver<SetupEvent>) -> Vec<SetupEvent> {
    let mut collected = Vec::new();
    loop {
        let event = events
            .recv_timeout(Duration::from_secs(60))
            .expect("the runner keeps reporting until it finishes");
        let finished = matches!(event, SetupEvent::Finished(_));
        collected.push(event);
        if finished {
            return collected;
        }
    }
}

fn started_ids(events: &[SetupEvent]) -> Vec<String> {
    events
        .iter()
        .filter_map(|event| match event {
            SetupEvent::StepStarted { id, .. } => Some(id.clone()),
            _ => None,
        })
        .collect()
}

fn skipped_ids(events: &[SetupEvent]) -> Vec<String> {
    events
        .iter()
        .filter_map(|event| match event {
            SetupEvent::StepSkipped { id, .. } => Some(id.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn a_profile_declares_no_setup_by_default() {
    assert!(MADE_UP_GAME.setup(&Settings::default()).is_empty());
}

#[test]
fn every_step_type_runs_in_order_and_a_rerun_skips_them_all() {
    let dir = fresh_dir("runner_all_steps");
    let context = context_in(&dir);
    std::fs::write(context.game_dir.join("game.exe"), KEY_BYTES).unwrap();
    write_signed_release(
        &dir.join("served/release"),
        7,
        "1.2.3",
        &[("victory.exe", "binary", TEST_PLATFORM, BINARY)],
    );
    let base_url = serve(vec![
        ("/streamline.dll".to_owned(), DLL_BYTES.to_vec()),
        (
            "/release/manifest.json".to_owned(),
            std::fs::read(dir.join("served/release/manifest.json")).unwrap(),
        ),
        (
            "/release/manifest.json.sig".to_owned(),
            std::fs::read(dir.join("served/release/manifest.json.sig")).unwrap(),
        ),
        ("/release/victory.exe".to_owned(), BINARY.to_vec()),
    ]);
    let marker = context.game_dir.join("warm.marker");
    let marker_text = marker.display().to_string();
    let steps = vec![
        verify_step(),
        prerequisites_step(&base_url),
        release_step(&base_url),
        command_step("warm", &["write-marker", &marker_text]),
    ];

    let runner = SetupRunner::start(steps.clone(), context.clone());
    let events = collect_until_finished(runner.events());
    assert_eq!(runner.wait(), SetupOutcome::Completed);
    assert_eq!(
        started_ids(&events),
        vec!["verify", "prereqs", "release", "warm"]
    );
    assert!(events.iter().any(|event| matches!(
        event,
        SetupEvent::Progress { step_id, done, .. } if step_id == "prereqs" && *done == DLL_BYTES.len() as u64
    )));
    assert_eq!(
        std::fs::read(context.game_dir.join("sl.interposer.dll")).unwrap(),
        DLL_BYTES
    );
    assert_eq!(
        std::fs::read(context.tools_dir.join("victory/victory.exe")).unwrap(),
        BINARY
    );
    assert!(marker.exists());

    let rerun = SetupRunner::start(steps, context);
    let rerun_events = collect_until_finished(rerun.events());
    assert_eq!(rerun.wait(), SetupOutcome::Completed);
    assert!(started_ids(&rerun_events).is_empty());
    assert_eq!(
        skipped_ids(&rerun_events),
        vec!["verify", "prereqs", "release", "warm"]
    );
}

#[test]
fn a_failed_step_stops_the_run_and_a_rerun_resumes_at_it() {
    let dir = fresh_dir("runner_resume");
    let context = context_in(&dir);
    std::fs::write(context.game_dir.join("game.exe"), KEY_BYTES).unwrap();
    let marker = context.game_dir.join("fixed.marker");
    let marker_text = marker.display().to_string();
    let steps = vec![
        verify_step(),
        command_step("needs-fix", &["needs-marker", &marker_text]),
        command_step("after", &["ok"]),
    ];

    let first = SetupRunner::start(steps.clone(), context.clone());
    let first_events = collect_until_finished(first.events());
    match first.wait() {
        SetupOutcome::Failed { step_id, message } => {
            assert_eq!(step_id, "needs-fix");
            assert!(message.contains("marker missing"), "{message}");
        }
        other => panic!("expected a failure, got {other:?}"),
    }
    assert_eq!(started_ids(&first_events), vec!["verify", "needs-fix"]);
    let saved = SetupState::load(&context.state_path(), &context.game_dir);
    assert_eq!(saved.done_ids(), vec!["verify"]);

    std::fs::write(&marker, b"fixed").unwrap();
    let second = SetupRunner::start(steps.clone(), context.clone());
    let second_events = collect_until_finished(second.events());
    assert_eq!(second.wait(), SetupOutcome::Completed);
    assert_eq!(skipped_ids(&second_events), vec!["verify"]);
    assert_eq!(started_ids(&second_events), vec!["needs-fix", "after"]);
}

#[test]
fn a_done_step_whose_check_now_fails_runs_again() {
    let dir = fresh_dir("runner_recheck");
    let context = context_in(&dir);
    std::fs::write(context.game_dir.join("game.exe"), KEY_BYTES).unwrap();
    let steps = vec![verify_step(), command_step("after", &["ok"])];
    let first = SetupRunner::start(steps.clone(), context.clone());
    collect_until_finished(first.events());
    assert_eq!(first.wait(), SetupOutcome::Completed);

    std::fs::remove_file(context.game_dir.join("game.exe")).unwrap();
    let second = SetupRunner::start(steps, context.clone());
    let events = collect_until_finished(second.events());
    match second.wait() {
        SetupOutcome::Failed { step_id, message } => {
            assert_eq!(step_id, "verify");
            assert!(message.contains("game.exe"), "{message}");
        }
        other => panic!("expected a failure, got {other:?}"),
    }
    assert_eq!(started_ids(&events), vec!["verify"]);
    let saved = SetupState::load(&context.state_path(), &context.game_dir);
    assert_eq!(saved.done_ids(), vec!["after"]);
}

#[test]
fn a_changed_step_definition_is_not_treated_as_done() {
    let dir = fresh_dir("runner_fingerprint");
    let context = context_in(&dir);
    let first = SetupRunner::start(vec![command_step("warm", &["ok"])], context.clone());
    collect_until_finished(first.events());
    assert_eq!(first.wait(), SetupOutcome::Completed);
    let changed = SetupRunner::start(vec![command_step("warm", &["garbage"])], context);
    let events = collect_until_finished(changed.events());
    assert_eq!(changed.wait(), SetupOutcome::Completed);
    assert_eq!(started_ids(&events), vec!["warm"]);
}

#[test]
fn a_hash_mismatch_in_a_prerequisite_fails_its_step() {
    let dir = fresh_dir("runner_bad_prerequisite");
    let context = context_in(&dir);
    let base_url = serve(vec![(
        "/streamline.dll".to_owned(),
        b"wrong bytes".to_vec(),
    )]);
    let runner = SetupRunner::start(vec![prerequisites_step(&base_url)], context.clone());
    collect_until_finished(runner.events());
    assert!(matches!(
        runner.wait(),
        SetupOutcome::Failed { step_id, .. } if step_id == "prereqs"
    ));
    assert!(!context.game_dir.join("sl.interposer.dll").exists());
}

#[test]
fn cancel_stops_the_run_and_the_step_stays_unfinished() {
    let dir = fresh_dir("runner_cancel");
    let context = context_in(&dir);
    let steps = vec![command_step("warm", &["wait-cancel"])];
    let runner = SetupRunner::start(steps, context.clone());
    loop {
        let event = runner
            .events()
            .recv_timeout(Duration::from_secs(60))
            .expect("progress arrives");
        if matches!(event, SetupEvent::Progress { .. }) {
            break;
        }
    }
    runner.cancel();
    let rest = collect_until_finished(runner.events());
    assert_eq!(
        rest.last(),
        Some(&SetupEvent::Finished(SetupOutcome::Cancelled))
    );
    assert_eq!(runner.wait(), SetupOutcome::Cancelled);
    assert!(
        SetupState::load(&context.state_path(), &context.game_dir)
            .done_ids()
            .is_empty()
    );
}
