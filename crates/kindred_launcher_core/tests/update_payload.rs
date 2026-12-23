use std::path::Path;

use kindred_hook::build_gate::PeIdentity;
use kindred_hook::net::LinkFiles;
use kindred_launcher_core::GameProfile;
use kindred_launcher_core::profile::{GamePayload, PayloadPlace};
use kindred_launcher_core::update::{
    AvailableUpdate, OwnBuild, PayloadTarget, UpdateError, UpdateSource,
    apply_hook_update_with_payload, download_verified, ensure_game_payload,
    ensure_game_payload_for_build, ensure_missing_hooks_for_build, fetch_release,
    install_game_payload, parse_manifest,
};
use kindred_wire::EnvPrefixes;

use crate::scratch::fresh_dir;
use crate::setup_support::serve;
use crate::update_support::{
    HOOK_DLL, OVERLAY_DLL, PAYLOAD_GAME, PAYLOAD_GAME_ID, PAYLOAD_GAMES, PayloadGame, ReleaseFile,
    TOOL_EXE, manifest_with, release_key, release_routes,
};

fn payload_files() -> Vec<ReleaseFile> {
    vec![
        ReleaseFile::launcher(b"new launcher"),
        ReleaseFile::new(HOOK_DLL, "hook", b"new hook"),
        ReleaseFile::new(TOOL_EXE, "binary", b"new tool"),
        ReleaseFile::new(OVERLAY_DLL, "binary", b"new overlay"),
    ]
}

fn release_from(files: &[ReleaseFile]) -> AvailableUpdate {
    let manifest = manifest_with("bbbbbbb", files, "");
    let base = serve(release_routes("/r/", &manifest, files));
    fetch_release(
        &UpdateSource::ManifestUrl(format!("{base}/r/manifest.json")),
        &release_key(),
        std::env::consts::OS,
        PAYLOAD_GAME_ID,
        "kindred-test",
    )
    .expect("the release is fetched")
}

fn target_in(dir: &Path) -> PayloadTarget {
    PayloadTarget::for_profile(&PAYLOAD_GAME, Path::new("/launcher"), None, Some(dir))
        .expect("the game declares a payload")
}

fn read(path: &Path) -> Vec<u8> {
    std::fs::read(path).expect("file reads")
}

fn leftovers(dir: &Path) -> Vec<String> {
    std::fs::read_dir(dir)
        .expect("dir lists")
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".new") || name.ends_with(".old"))
        .collect()
}

#[test]
fn the_payload_resolves_to_its_declared_place() {
    let in_game = PayloadGame {
        place: PayloadPlace::InGameFolder("bin"),
    };
    assert_eq!(
        PayloadTarget::for_profile(&in_game, Path::new("/l"), None, Some(Path::new("/w"))),
        None
    );
    let target = PayloadTarget::for_profile(&in_game, Path::new("/l"), Some(Path::new("/g")), None)
        .expect("the game folder is known");
    assert_eq!(target.dir, Path::new("/g").join("bin"));
    assert_eq!(target.file_names, vec![TOOL_EXE, OVERLAY_DLL]);
    assert!(target.running_exe_names.contains(&TOOL_EXE.to_owned()));
    assert!(
        target
            .running_exe_names
            .contains(&"payload_game.exe".to_owned())
    );
    let next_to = PayloadGame {
        place: PayloadPlace::NextToLauncher,
    };
    let target = PayloadTarget::for_profile(&next_to, Path::new("/l"), None, None)
        .expect("the launcher folder is always known");
    assert_eq!(target.dir, Path::new("/l"));
}

#[test]
fn a_fresh_install_bootstraps_the_payload_into_an_empty_folder() {
    let dir = fresh_dir("payload_bootstrap").join("tools");
    let target = target_in(&dir);
    assert_eq!(target.missing_files(), vec![TOOL_EXE, OVERLAY_DLL]);
    let release = release_from(&payload_files());
    let lines = install_game_payload(&release, std::slice::from_ref(&target), &|_| false)
        .expect("the payload installs");
    assert!(target.is_complete(&release.plan));
    assert_eq!(read(&dir.join(TOOL_EXE)), b"new tool");
    assert_eq!(read(&dir.join(OVERLAY_DLL)), b"new overlay");
    assert_eq!(lines.len(), 2);
    assert!(leftovers(&dir).is_empty());
}

#[test]
fn an_update_swaps_the_old_payload_for_the_new_one() {
    let dir = fresh_dir("payload_swap");
    std::fs::write(dir.join(TOOL_EXE), b"old tool").expect("old tool writes");
    std::fs::write(dir.join(OVERLAY_DLL), b"old overlay").expect("old overlay writes");
    let release = release_from(&payload_files());
    install_game_payload(&release, &[target_in(&dir)], &|_| false).expect("the payload installs");
    assert_eq!(read(&dir.join(TOOL_EXE)), b"new tool");
    assert_eq!(read(&dir.join(OVERLAY_DLL)), b"new overlay");
    assert!(leftovers(&dir).is_empty());
}

#[test]
fn a_file_with_a_bad_hash_leaves_every_old_file_in_place() {
    let dir = fresh_dir("payload_bad_hash");
    std::fs::write(dir.join(TOOL_EXE), b"old tool").expect("old tool writes");
    std::fs::write(dir.join(OVERLAY_DLL), b"old overlay").expect("old overlay writes");
    let mut files = payload_files();
    files[3].served = b"evil overlay".to_vec();
    let release = release_from(&files);
    let error = install_game_payload(&release, &[target_in(&dir)], &|_| false)
        .expect_err("the bad overlay is refused");
    assert!(matches!(error, UpdateError::StaleCopy(_)), "{error}");
    assert_eq!(read(&dir.join(TOOL_EXE)), b"old tool");
    assert_eq!(read(&dir.join(OVERLAY_DLL)), b"old overlay");
    assert!(leftovers(&dir).is_empty());
}

#[test]
fn nothing_is_swapped_while_the_game_runs() {
    let dir = fresh_dir("payload_running");
    std::fs::write(dir.join(TOOL_EXE), b"old tool").expect("old tool writes");
    let release = release_from(&payload_files());
    let error = install_game_payload(&release, &[target_in(&dir)], &|_| true)
        .expect_err("a running game blocks the swap");
    assert!(matches!(error, UpdateError::GameRunning(_)), "{error}");
    assert_eq!(read(&dir.join(TOOL_EXE)), b"old tool");
    assert!(!dir.join(OVERLAY_DLL).exists());
    assert!(leftovers(&dir).is_empty());
}

#[test]
fn a_game_that_starts_during_the_download_still_blocks_the_swap() {
    let dir = fresh_dir("payload_started_during");
    std::fs::write(dir.join(TOOL_EXE), b"old tool").expect("old tool writes");
    let release = release_from(&payload_files());
    let calls = std::cell::Cell::new(0);
    let error = install_game_payload(&release, &[target_in(&dir)], &|_| {
        calls.set(calls.get() + 1);
        calls.get() > 1
    })
    .expect_err("the second check sees the game");
    assert!(matches!(error, UpdateError::GameRunning(_)), "{error}");
    assert_eq!(read(&dir.join(TOOL_EXE)), b"old tool");
    assert!(leftovers(&dir).is_empty());
}

#[test]
fn a_release_without_this_games_files_leaves_them_alone() {
    let dir = fresh_dir("payload_absent");
    std::fs::write(dir.join(TOOL_EXE), b"old tool").expect("old tool writes");
    let files = vec![
        ReleaseFile::launcher(b"new launcher"),
        ReleaseFile::new(HOOK_DLL, "hook", b"new hook"),
    ];
    let release = release_from(&files);
    let lines = install_game_payload(&release, &[target_in(&dir)], &|_| false)
        .expect("nothing to do is fine");
    assert_eq!(read(&dir.join(TOOL_EXE)), b"old tool");
    assert!(lines[0].contains("left as they are"), "{lines:?}");
}

#[test]
fn a_release_missing_one_declared_file_is_refused() {
    let dir = fresh_dir("payload_one_missing");
    let files = vec![
        ReleaseFile::launcher(b"new launcher"),
        ReleaseFile::new(TOOL_EXE, "binary", b"new tool"),
    ];
    let release = release_from(&files);
    let error = install_game_payload(&release, &[target_in(&dir)], &|_| false)
        .expect_err("the overlay is missing");
    assert!(matches!(error, UpdateError::MissingFile(_)), "{error}");
    assert!(!dir.join(TOOL_EXE).exists());
}

#[test]
fn a_release_with_game_files_and_no_hook_is_a_valid_update() {
    let files = vec![
        ReleaseFile::launcher(b"new launcher"),
        ReleaseFile::new(TOOL_EXE, "binary", b"new tool"),
        ReleaseFile::new(OVERLAY_DLL, "binary", b"new overlay"),
    ];
    let release = release_from(&files);
    assert!(release.plan.hooks.is_empty());
    assert!(release.plan.has_game_files_for(PAYLOAD_GAME_ID));
}

#[test]
fn the_self_update_swaps_the_hook_and_the_payload_together() {
    let root = fresh_dir("payload_with_hook");
    let launcher_dir = root.join("launcher");
    let tools = root.join("tools");
    std::fs::create_dir_all(&launcher_dir).expect("launcher dir creates");
    std::fs::write(launcher_dir.join(HOOK_DLL), b"old hook").expect("old hook writes");
    let release = release_from(&payload_files());
    let lines = apply_hook_update_with_payload(
        &release,
        &launcher_dir.join("launcher.bin"),
        &PAYLOAD_GAMES,
        &[target_in(&tools)],
        &|_| false,
    )
    .expect("the update applies");
    assert_eq!(read(&launcher_dir.join(HOOK_DLL)), b"new hook");
    assert_eq!(read(&tools.join(TOOL_EXE)), b"new tool");
    assert!(lines.iter().any(|line| line.contains("hook")), "{lines:?}");
    assert!(leftovers(&launcher_dir).is_empty());
}

#[test]
fn a_bad_payload_file_keeps_the_old_hook_too() {
    let root = fresh_dir("payload_rolls_back_hook");
    let launcher_dir = root.join("launcher");
    std::fs::create_dir_all(&launcher_dir).expect("launcher dir creates");
    std::fs::write(launcher_dir.join(HOOK_DLL), b"old hook").expect("old hook writes");
    let mut files = payload_files();
    files[2].served = b"evil tool".to_vec();
    let release = release_from(&files);
    apply_hook_update_with_payload(
        &release,
        &launcher_dir.join("launcher.bin"),
        &PAYLOAD_GAMES,
        &[target_in(&root.join("tools"))],
        &|_| false,
    )
    .expect_err("the bad tool is refused");
    assert_eq!(read(&launcher_dir.join(HOOK_DLL)), b"old hook");
    assert!(!root.join("tools").join(TOOL_EXE).exists());
}

fn subfolder_files() -> Vec<ReleaseFile> {
    let mut files = payload_files();
    files[0].name = "u1/launcher.bin";
    files
}

#[test]
fn a_payload_file_that_differs_from_the_manifest_is_not_complete() {
    let dir = fresh_dir("payload_is_complete_by_hash");
    let target = target_in(&dir);
    let release = release_from(&payload_files());
    assert!(!target.is_complete(&release.plan));
    std::fs::write(dir.join(TOOL_EXE), b"old tool").expect("old tool writes");
    std::fs::write(dir.join(OVERLAY_DLL), b"new overlay").expect("overlay writes");
    assert_eq!(target.files_to_install(&release.plan), vec![TOOL_EXE]);
    std::fs::write(dir.join(TOOL_EXE), b"new tool").expect("tool writes");
    assert!(target.is_complete(&release.plan));
}

#[test]
fn ensuring_the_payload_installs_missing_and_outdated_files_only_when_needed() {
    let dir = fresh_dir("payload_ensure");
    let target = target_in(&dir);
    let release = release_from(&payload_files());
    let lines = ensure_game_payload(&release, std::slice::from_ref(&target), &|_| false)
        .expect("a missing payload installs");
    assert!(lines[0].contains("need"), "{lines:?}");
    assert_eq!(read(&dir.join(TOOL_EXE)), b"new tool");
    let again = ensure_game_payload(&release, std::slice::from_ref(&target), &|_| false)
        .expect("a current payload is left");
    assert_eq!(again.len(), 1, "{again:?}");
    assert!(again[0].contains("already match"), "{again:?}");
    std::fs::write(dir.join(OVERLAY_DLL), b"stale overlay").expect("stale overlay writes");
    ensure_game_payload(&release, std::slice::from_ref(&target), &|_| false)
        .expect("an outdated payload is replaced");
    assert_eq!(read(&dir.join(OVERLAY_DLL)), b"new overlay");
}

#[test]
fn a_manifest_may_name_the_launcher_under_a_subfolder() {
    let release = release_from(&subfolder_files());
    assert_eq!(release.plan.launcher.name, "u1/launcher.bin");
    assert_eq!(release.plan.launcher.local_name(), "launcher.bin");
    assert!(
        release
            .file_url("u1/launcher.bin")
            .contains("/r/u1/launcher.bin")
    );
}

#[test]
fn a_subfolder_launcher_is_downloaded_from_its_folder_to_its_plain_name() {
    let dir = fresh_dir("payload_subfolder_launcher");
    let release = release_from(&subfolder_files());
    let destination = dir.join(release.plan.launcher.local_name());
    download_verified(
        &release.file_url(&release.plan.launcher.name),
        &release.plan.launcher,
        &destination,
        "kindred-test",
    )
    .expect("the launcher downloads from the subfolder");
    assert_eq!(read(&destination), b"new launcher");
}

#[test]
fn a_manifest_name_that_climbs_out_is_refused() {
    for bad in [
        "../x.exe",
        "a//b.exe",
        "/abs.exe",
        "a\\\\b.exe",
        "u1/..",
        "",
    ] {
        let mut files = payload_files();
        files[0].name = Box::leak(bad.to_owned().into_boxed_str());
        let manifest = manifest_with("bbbbbbb", &files, "");
        assert!(
            parse_manifest(&manifest).is_err(),
            "{bad:?} must be refused"
        );
    }
}

#[test]
fn a_launcher_only_folder_gets_its_payload_from_a_served_manifest_with_a_subfolder_launcher() {
    let dir = fresh_dir("payload_launcher_only");
    let target = target_in(&dir);
    assert_eq!(target.missing_files(), vec![TOOL_EXE, OVERLAY_DLL]);
    let release = release_from(&subfolder_files());
    let lines = ensure_game_payload(&release, std::slice::from_ref(&target), &|_| false)
        .expect("the payload installs");
    assert!(
        lines.iter().any(|line| line.contains("downloaded")),
        "{lines:?}"
    );
    assert!(target.is_complete(&release.plan));
    assert_eq!(read(&dir.join(TOOL_EXE)), b"new tool");
    assert_eq!(read(&dir.join(OVERLAY_DLL)), b"new overlay");
    assert!(leftovers(&dir).is_empty());
}

#[test]
fn two_launchers_ensuring_the_same_folder_at_once_both_end_with_the_files_in_place() {
    const ROUNDS: usize = 15;
    for round in 0..ROUNDS {
        let dir = fresh_dir(&format!("payload_two_launchers_{round}"));
        let release = std::sync::Arc::new(release_from(&payload_files()));
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
        let workers: Vec<_> = (0..2)
            .map(|_| {
                let (dir, release, barrier) = (dir.clone(), release.clone(), barrier.clone());
                std::thread::spawn(move || {
                    barrier.wait();
                    ensure_game_payload(&release, &[target_in(&dir)], &|_| false)
                })
            })
            .collect();
        for worker in workers {
            worker
                .join()
                .expect("worker finishes")
                .unwrap_or_else(|error| panic!("round {round}: {error}"));
        }
        assert_eq!(read(&dir.join(TOOL_EXE)), b"new tool");
        assert_eq!(read(&dir.join(OVERLAY_DLL)), b"new overlay");
        assert!(leftovers(&dir).is_empty(), "round {round}");
    }
}

#[derive(Debug)]
struct DirPayloadGame {
    dirs: &'static [&'static str],
}

impl GameProfile for DirPayloadGame {
    fn game_id(&self) -> &'static str {
        PAYLOAD_GAME.game_id()
    }

    fn display_name(&self) -> &'static str {
        PAYLOAD_GAME.display_name()
    }

    fn steam_app_id(&self) -> &'static str {
        PAYLOAD_GAME.steam_app_id()
    }

    fn install_folder_name(&self) -> &'static str {
        PAYLOAD_GAME.install_folder_name()
    }

    fn exe_names(&self) -> &'static [&'static str] {
        PAYLOAD_GAME.exe_names()
    }

    fn supported_exe_builds(&self) -> &'static [PeIdentity] {
        PAYLOAD_GAME.supported_exe_builds()
    }

    fn loader_dll_name(&self) -> &'static str {
        PAYLOAD_GAME.loader_dll_name()
    }

    fn hook_dll_name(&self) -> &'static str {
        PAYLOAD_GAME.hook_dll_name()
    }

    fn env_prefixes(&self) -> EnvPrefixes {
        PAYLOAD_GAME.env_prefixes()
    }

    fn link_files(&self) -> LinkFiles {
        PAYLOAD_GAME.link_files()
    }

    fn game_payload(&self) -> Option<GamePayload> {
        PAYLOAD_GAME.game_payload()
    }

    fn game_payload_dirs(&self) -> &'static [&'static str] {
        self.dirs
    }
}

#[test]
fn game_payload_dirs_discovers_and_downloads_nested_files() {
    let dir = fresh_dir("payload_dir_prefixes");
    let profile = DirPayloadGame {
        dirs: &["shader-replace", "", "/"],
    };
    let target = PayloadTarget::for_profile(&profile, Path::new("/launcher"), None, Some(&dir))
        .expect("the game declares a payload");
    assert_eq!(target.dir_prefixes, vec!["shader-replace/"]);

    let mut files = payload_files();
    files.push(ReleaseFile::new(
        "shader-replace/a.dxil",
        "binary",
        b"dxil a",
    ));
    files.push(ReleaseFile::new(
        "shader-replace/sub/b.dxil",
        "binary",
        b"dxil b",
    ));
    files.push(ReleaseFile::new("other/ignored.bin", "binary", b"ignored"));
    let release = release_from(&files);

    assert_eq!(
        target.expected_names(&release.plan),
        vec![
            TOOL_EXE,
            OVERLAY_DLL,
            "shader-replace/a.dxil",
            "shader-replace/sub/b.dxil",
        ]
    );
    let lines = ensure_game_payload(&release, std::slice::from_ref(&target), &|_| false)
        .expect("the nested payload installs");
    assert!(
        lines
            .iter()
            .any(|line| line.contains("shader-replace/sub/b.dxil")),
        "{lines:?}"
    );
    assert!(target.is_complete(&release.plan));
    assert_eq!(read(&dir.join(TOOL_EXE)), b"new tool");
    assert_eq!(read(&dir.join(OVERLAY_DLL)), b"new overlay");
    assert_eq!(read(&dir.join("shader-replace/a.dxil")), b"dxil a");
    assert_eq!(read(&dir.join("shader-replace/sub/b.dxil")), b"dxil b");
    assert!(!dir.join("other/ignored.bin").exists());
    assert!(leftovers(&dir.join("shader-replace")).is_empty());
    assert!(leftovers(&dir.join("shader-replace/sub")).is_empty());

    let again = ensure_game_payload(&release, std::slice::from_ref(&target), &|_| false)
        .expect("matching files need no work");
    assert_eq!(again.len(), 1, "{again:?}");
    assert!(again[0].contains("already match"), "{again:?}");
}

#[test]
fn ensure_game_payload_skips_unchanged_files_when_new_subdir_file_is_added() {
    let dir = fresh_dir("payload_skip_unchanged_with_new_subdir");
    let profile = DirPayloadGame {
        dirs: &["shader-replace/"],
    };
    let target = PayloadTarget::for_profile(&profile, Path::new("/launcher"), None, Some(&dir))
        .expect("the game declares a payload");

    let mut initial = payload_files();
    initial.push(ReleaseFile::new(
        "shader-replace/a.dxil",
        "binary",
        b"dxil a",
    ));
    let first_release = release_from(&initial);
    ensure_game_payload(&first_release, std::slice::from_ref(&target), &|_| false)
        .expect("initial payload installs");

    let mut broken_tool = ReleaseFile::new(TOOL_EXE, "binary", b"new tool");
    broken_tool.served = b"must not be downloaded".to_vec();
    let mut broken_overlay = ReleaseFile::new(OVERLAY_DLL, "binary", b"new overlay");
    broken_overlay.served = b"must not be downloaded".to_vec();
    let mut broken_a = ReleaseFile::new("shader-replace/a.dxil", "binary", b"dxil a");
    broken_a.served = b"must not be downloaded".to_vec();
    let next_files = vec![
        ReleaseFile::launcher(b"new launcher"),
        ReleaseFile::new(HOOK_DLL, "hook", b"new hook"),
        broken_tool,
        broken_overlay,
        broken_a,
        ReleaseFile::new("shader-replace/sub/b.dxil", "binary", b"dxil b"),
    ];
    let second_release = release_from(&next_files);

    assert_eq!(
        target.files_to_install(&second_release.plan),
        vec!["shader-replace/sub/b.dxil"]
    );
    let lines = ensure_game_payload(&second_release, std::slice::from_ref(&target), &|_| false)
        .expect("only the new subdir file is downloaded");
    assert!(
        lines
            .iter()
            .any(|line| line.contains("downloaded and verified shader-replace/sub/b.dxil")),
        "{lines:?}"
    );
    assert!(
        !lines
            .iter()
            .any(|line| line.contains(&format!("downloaded and verified {TOOL_EXE}"))),
        "{lines:?}"
    );
    assert!(
        !lines
            .iter()
            .any(|line| line.contains("downloaded and verified shader-replace/a.dxil")),
        "{lines:?}"
    );
    assert_eq!(read(&dir.join(TOOL_EXE)), b"new tool");
    assert_eq!(read(&dir.join("shader-replace/a.dxil")), b"dxil a");
    assert_eq!(read(&dir.join("shader-replace/sub/b.dxil")), b"dxil b");
    assert!(target.is_complete(&second_release.plan));
}

#[test]
fn update_plan_game_file_matches_flat_and_relative_paths() {
    let files = vec![
        ReleaseFile::launcher(b"new launcher"),
        ReleaseFile::new("u1/tool.exe", "binary", b"new tool"),
        ReleaseFile::new(OVERLAY_DLL, "binary", b"new overlay"),
        ReleaseFile::new("shader-replace/a.dxil", "binary", b"dxil a"),
        ReleaseFile::new("shader-replace/sub/a.dxil", "binary", b"dxil sub a"),
    ];
    let release = release_from(&files);

    assert_eq!(
        release
            .plan
            .game_file(PAYLOAD_GAME_ID, "tool.exe")
            .map(|file| file.name.as_str()),
        Some("u1/tool.exe")
    );
    assert_eq!(
        release
            .plan
            .game_file(PAYLOAD_GAME_ID, OVERLAY_DLL)
            .map(|file| file.name.as_str()),
        Some(OVERLAY_DLL)
    );
    assert_eq!(
        release
            .plan
            .game_file(PAYLOAD_GAME_ID, "shader-replace/a.dxil")
            .map(|file| file.name.as_str()),
        Some("shader-replace/a.dxil")
    );
    assert_eq!(
        release
            .plan
            .game_file(PAYLOAD_GAME_ID, "shader-replace/sub/a.dxil")
            .map(|file| file.name.as_str()),
        Some("shader-replace/sub/a.dxil")
    );
    assert_eq!(
        release.plan.game_file(PAYLOAD_GAME_ID, "other/a.dxil"),
        None
    );
    assert_eq!(
        release
            .plan
            .game_file(PAYLOAD_GAME_ID, "shader-replace/missing.dxil"),
        None
    );
}

#[test]
fn newer_local_build_keeps_existing_game_files_when_manifest_is_older() {
    let dir = fresh_dir("payload_keep_newer");
    std::fs::write(dir.join(TOOL_EXE), b"local newer tool").expect("local tool writes");
    std::fs::write(dir.join(OVERLAY_DLL), b"local newer overlay").expect("local overlay writes");
    std::fs::write(dir.join(HOOK_DLL), b"local newer hook").expect("local hook writes");
    let mut release = release_from(&payload_files());
    release.base_url = "http://127.0.0.1:0/".to_owned();
    let own = OwnBuild {
        commit: "ccccccc".to_owned(),
        commit_time: release.manifest.commit_time + 100,
        installed_commit: None,
        version: None,
    };
    let target = target_in(&dir);
    let lines = ensure_game_payload_for_build(&release, &own, std::slice::from_ref(&target), &|_| {
        false
    })
    .expect("older manifest does not download or overwrite local files");
    assert!(
        lines
            .iter()
            .any(|line| line.contains("keeping local game files for")
                && line.contains(&release.manifest.build_name())),
        "{lines:?}"
    );
    let hook_lines = ensure_missing_hooks_for_build(&release, &own, &dir, &[target])
        .expect("older manifest does not overwrite local hook");
    assert!(hook_lines.is_empty(), "{hook_lines:?}");
    assert_eq!(read(&dir.join(TOOL_EXE)), b"local newer tool");
    assert_eq!(read(&dir.join(OVERLAY_DLL)), b"local newer overlay");
    assert_eq!(read(&dir.join(HOOK_DLL)), b"local newer hook");
}

#[test]
fn newer_local_build_downloads_only_missing_files_without_overwriting_existing() {
    let dir = fresh_dir("payload_newer_missing_only");
    std::fs::write(dir.join(TOOL_EXE), b"local newer tool").expect("local tool writes");
    let mut files = payload_files();
    files[2].served = b"must not download older tool".to_vec();
    let release = release_from(&files);
    let own = OwnBuild {
        commit: "ccccccc".to_owned(),
        commit_time: release.manifest.commit_time + 100,
        installed_commit: None,
        version: None,
    };
    let target = target_in(&dir);
    let lines = ensure_game_payload_for_build(&release, &own, &[target], &|_| false)
        .expect("missing file installs while existing newer file stays");
    assert!(
        lines
            .iter()
            .any(|line| line.contains(&format!("downloaded and verified {OVERLAY_DLL}"))),
        "{lines:?}"
    );
    assert!(
        !lines
            .iter()
            .any(|line| line.contains(&format!("downloaded and verified {TOOL_EXE}"))),
        "{lines:?}"
    );
    assert_eq!(read(&dir.join(TOOL_EXE)), b"local newer tool");
    assert_eq!(read(&dir.join(OVERLAY_DLL)), b"new overlay");
}

#[test]
fn manifest_newer_or_equal_replaces_mismatched_game_files() {
    let dir = fresh_dir("payload_replace_newer_or_equal");
    let release = release_from(&payload_files());
    let target = target_in(&dir);

    std::fs::write(dir.join(TOOL_EXE), b"stale tool").expect("stale tool writes");
    std::fs::write(dir.join(OVERLAY_DLL), b"new overlay").expect("overlay writes");
    let older_own = OwnBuild {
        commit: "aaaaaaa".to_owned(),
        commit_time: release.manifest.commit_time - 10,
        installed_commit: None,
        version: None,
    };
    ensure_game_payload_for_build(&release, &older_own, std::slice::from_ref(&target), &|_| false)
        .expect("newer manifest replaces stale file");
    assert_eq!(read(&dir.join(TOOL_EXE)), b"new tool");

    std::fs::write(dir.join(TOOL_EXE), b"corrupt tool").expect("corrupt tool writes");
    let equal_own = OwnBuild {
        commit: "ccccccc".to_owned(),
        commit_time: release.manifest.commit_time + 100,
        installed_commit: None,
        version: release.manifest.version.clone(),
    };
    ensure_game_payload_for_build(&release, &equal_own, &[target], &|_| false)
        .expect("equal manifest repairs mismatched file");
    assert_eq!(read(&dir.join(TOOL_EXE)), b"new tool");
}
