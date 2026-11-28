use std::collections::HashMap;
use std::process::Command;

use kindred_launcher_core::prerequisites::{Artifact, Payload, Prerequisite, Requirement};
use kindred_launcher_core::setup::{
    CommandSpec, CommandWrapper, PrerequisitesSpec, ReleaseSpec, SetupStep,
};

use crate::setup_support::{FAKE_CHILD, command_spec};

const CHILD_RUNS: usize = 4;
const FINGERPRINT_PREFIX: &str = "fingerprint ";

fn command_step(spec: CommandSpec) -> SetupStep {
    SetupStep::RunCommand(spec)
}

fn child_fingerprint() -> String {
    let output = Command::new(FAKE_CHILD)
        .arg("fingerprint")
        .output()
        .expect("the child runs");
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .find_map(|line| line.strip_prefix(FINGERPRINT_PREFIX).map(str::to_owned))
        .expect("the child prints a fingerprint")
}

fn hash_map_env() -> Vec<(String, String)> {
    let env: HashMap<String, String> = (0..24)
        .map(|index| (format!("KEY_{index}"), format!("value {index}")))
        .collect();
    env.into_iter().collect()
}

fn prerequisite(id: &str, requirement: Requirement, url: &str) -> Prerequisite {
    Prerequisite {
        id: id.to_owned(),
        title: format!("{id} files"),
        licence_notice: "licence".to_owned(),
        requirement,
        artifact: Artifact {
            url: url.to_owned(),
            sha256: "0".repeat(64),
            size: Some(10),
            payload: Payload::File {
                destination: "x.dll".to_owned(),
            },
        },
    }
}

#[test]
fn a_step_has_the_same_fingerprint_in_every_process() {
    let here = command_step(CommandSpec {
        id: "warm".to_owned(),
        title: "Warm up".to_owned(),
        program: "umu-run".to_owned(),
        args: vec!["--flag".to_owned()],
        env: hash_map_env(),
        done_marker: Some("marker".to_owned()),
        done_key: None,
        wrapper: CommandWrapper::Inherit,
    })
    .fingerprint();
    for _ in 0..CHILD_RUNS {
        assert_eq!(child_fingerprint(), here);
    }
}

#[test]
fn env_order_does_not_change_the_fingerprint() {
    let mut forward = command_spec("warm", &["ok"]);
    forward.env = vec![("A".into(), "1".into()), ("B".into(), "2".into())];
    let mut backward = forward.clone();
    backward.env.reverse();
    assert_eq!(
        command_step(forward).fingerprint(),
        command_step(backward).fingerprint()
    );
}

#[test]
fn a_command_field_change_without_a_done_key_invalidates() {
    let base = command_spec("warm", &["ok"]);
    let before = command_step(base.clone()).fingerprint();
    let mut args = base.clone();
    args.args.push("more".to_owned());
    let mut env = base.clone();
    env.env.push(("A".into(), "1".into()));
    let mut wrapper = base.clone();
    wrapper.wrapper = CommandWrapper::Inherit;
    let mut marker = base.clone();
    marker.done_marker = Some("m".to_owned());
    let mut program = base;
    program.program = "other".to_owned();
    for changed in [args, env, wrapper, marker, program] {
        assert_ne!(command_step(changed).fingerprint(), before);
    }
}

#[test]
fn the_title_never_changes_the_fingerprint() {
    let base = command_spec("warm", &["ok"]);
    let mut renamed = base.clone();
    renamed.title = "A different title".to_owned();
    assert_eq!(
        command_step(base).fingerprint(),
        command_step(renamed).fingerprint()
    );
}

#[test]
fn a_done_key_ignores_every_other_field() {
    let mut base = command_spec("warm", &["ok"]);
    base.done_key = Some("v1".to_owned());
    let before = command_step(base.clone()).fingerprint();
    let mut other = base.clone();
    other.args = vec!["changed".to_owned()];
    other.env = vec![("A".into(), "1".into())];
    other.program = "other".to_owned();
    other.done_marker = Some("m".to_owned());
    other.wrapper = CommandWrapper::Inherit;
    other.title = "Other".to_owned();
    assert_eq!(command_step(other.clone()).fingerprint(), before);
    other.done_key = Some("v2".to_owned());
    assert_ne!(command_step(other).fingerprint(), before);
    let mut other_id = base;
    other_id.id = "cool".to_owned();
    assert_ne!(command_step(other_id).fingerprint(), before);
}

#[test]
fn only_required_prerequisites_count_and_their_order_does_not() {
    let spec = |items: Vec<Prerequisite>| {
        SetupStep::FetchPrerequisites(PrerequisitesSpec {
            id: "extras".to_owned(),
            title: "Extras".to_owned(),
            prerequisites: items,
        })
        .fingerprint()
    };
    let a = prerequisite("a", Requirement::Required, "https://x/a");
    let b = prerequisite("b", Requirement::Required, "https://x/b");
    let opt = prerequisite("o", Requirement::OptIn, "https://x/o");
    assert_eq!(
        spec(vec![a.clone(), b.clone()]),
        spec(vec![b.clone(), a.clone(), opt])
    );
    let moved = prerequisite("a", Requirement::Required, "https://x/other");
    assert_ne!(spec(vec![a, b.clone()]), spec(vec![moved, b]));
}

#[test]
fn a_release_field_change_invalidates() {
    let base = ReleaseSpec {
        id: "mod".to_owned(),
        title: "Mod".to_owned(),
        manifest_url: "https://x/m.json".to_owned(),
        public_key_hex: "00".to_owned(),
        platform: "windows".to_owned(),
        install_dir: "mods".to_owned(),
        unpack_zip_binaries: false,
    };
    let mut changed = base.clone();
    changed.install_dir = "other".to_owned();
    assert_ne!(
        SetupStep::InstallRelease(base).fingerprint(),
        SetupStep::InstallRelease(changed).fingerprint()
    );
}
