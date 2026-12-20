use std::time::{Duration, Instant};

use eframe::egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use kindred_launcher::downloads::DownloadList;
use kindred_launcher::launcher::{Launcher, Screen};
use kindred_launcher::pages::{draw, draw_settings};
use kindred_launcher::style::apply_launcher_look;
use kindred_launcher_core::download::{FileState, ManifestFile, QueueEvent};
use kindred_launcher_core::plain_error::PlainError;

use crate::one_game::{DOWNLOADS_SOLO_GAME, SoloSession, solo_launcher};

const WINDOW_SIZE_PX: (f32, f32) = (1180.0, 760.0);
const FAILURE_SENTENCE: &str = "Could not download the file: the server could not be reached.";
const CORE_BYTES: u64 = 4_000;
const MOVIES_BYTES: u64 = 6_000;

fn file(path: &str, size: Option<u64>) -> ManifestFile {
    ManifestFile {
        path: path.to_owned(),
        url: format!("https://example.invalid/{path}"),
        size,
        sha256: None,
    }
}

fn three_files() -> DownloadList {
    DownloadList::with_files(vec![
        file("data/core.pak", Some(CORE_BYTES)),
        file("data/movies.pak", Some(MOVIES_BYTES)),
        file("data/extra.pak", None),
    ])
}

fn state(index: usize, state: FileState) -> QueueEvent {
    QueueEvent::State { index, state }
}

fn downloads_launcher(list: DownloadList) -> Launcher<SoloSession> {
    let mut launcher = solo_launcher();
    launcher.profile = &DOWNLOADS_SOLO_GAME;
    launcher.screen = Screen::Downloads;
    launcher.downloads = list;
    launcher
}

fn page_harness(launcher: Launcher<SoloSession>) -> Harness<'static, Launcher<SoloSession>> {
    Harness::builder()
        .with_size(vec2(WINDOW_SIZE_PX.0, WINDOW_SIZE_PX.1))
        .with_accessibility_check(false)
        .with_context_setup(apply_launcher_look)
        .build_ui_state(|ui, launcher| draw(ui, launcher, &mut ()), launcher)
}

#[test]
fn list_state_turns_events_into_rows_and_totals() {
    let start = Instant::now();
    let mut list = three_files();
    assert!(
        list.rows()
            .iter()
            .all(|row| row.state == FileState::Waiting)
    );
    assert_eq!(list.totals().size, None);

    list.apply(state(0, FileState::Downloading), start);
    list.apply(QueueEvent::Bytes { index: 0, done: 0 }, start);
    list.apply(
        QueueEvent::Bytes {
            index: 0,
            done: 2_000,
        },
        start + Duration::from_secs(2),
    );
    assert_eq!(list.rows()[0].done, 2_000);
    assert_eq!(list.rows()[0].rate.per_second(), Some(1_000.0));
    assert_eq!(list.total_rate().per_second(), Some(1_000.0));

    list.apply(state(0, FileState::Done), start + Duration::from_secs(4));
    list.apply(
        QueueEvent::Size {
            index: 2,
            size: 500,
        },
        start,
    );
    list.apply(state(1, FileState::Failed(PlainError::plain("no"))), start);
    let totals = list.totals();
    assert_eq!(list.rows()[0].done, CORE_BYTES);
    assert_eq!(list.rows()[0].rate.per_second(), None);
    assert_eq!(totals.done, CORE_BYTES);
    assert_eq!(totals.size, Some(CORE_BYTES + MOVIES_BYTES + 500));
    assert_eq!((totals.files_done, totals.files), (1, 3));
    assert_eq!(list.startable(), vec![2]);
}

#[test]
fn page_lists_every_file_with_its_state_and_the_total() {
    let mut list = three_files();
    list.apply(state(0, FileState::Done), Instant::now());
    list.apply(state(1, FileState::Downloading), Instant::now());
    let mut harness = page_harness(downloads_launcher(list));
    harness.run();
    harness.get_by_label("data/core.pak");
    harness.get_by_label("data/movies.pak");
    harness.get_by_label("data/extra.pak");
    harness.get_by_label("Done");
    harness.get_by_label("Downloading");
    harness.get_by_label("Waiting");
    harness.get_by_label("Total");
    harness.get_by_label("1 of 3 files");
    harness.get_by_label("Start");
    harness.get_by_label("Pause");
    harness.get_by_label("Cancel");
}

#[test]
fn a_failed_row_shows_its_message_and_a_retry_control() {
    let mut list = three_files();
    list.apply(
        state(1, FileState::Failed(PlainError::plain(FAILURE_SENTENCE))),
        Instant::now(),
    );
    let mut harness = page_harness(downloads_launcher(list));
    harness.run();
    harness.get_by_label("Failed");
    harness.get_by_label(FAILURE_SENTENCE);
    harness.get_by_label("Retry");
}

#[test]
fn the_downloads_entry_is_in_the_top_bar_only_for_a_profile_with_a_source() {
    let mut without = solo_launcher();
    without.screen = Screen::Home;
    let mut harness = page_harness(without);
    harness.run();
    assert!(harness.query_by_label("Downloads").is_none());

    let mut with = solo_launcher();
    with.profile = &DOWNLOADS_SOLO_GAME;
    let mut harness = page_harness(with);
    harness.run();
    harness.get_by_label("Downloads");
}

#[test]
fn files_at_once_is_clamped_to_one_through_eight() {
    let mut launcher = solo_launcher();
    assert_eq!(launcher.config.files_at_once(), 3);
    launcher.config.set_files_at_once(0);
    assert_eq!(launcher.config.files_at_once(), 1);
    launcher.config.set_files_at_once(99);
    assert_eq!(launcher.config.files_at_once(), 8);
    launcher.config.files_at_once = 40;
    assert_eq!(launcher.config.files_at_once(), 8);
}

fn settings_harness(launcher: Launcher<SoloSession>) -> Harness<'static, Launcher<SoloSession>> {
    Harness::builder()
        .with_size(vec2(WINDOW_SIZE_PX.0, WINDOW_SIZE_PX.1))
        .with_accessibility_check(false)
        .with_context_setup(apply_launcher_look)
        .build_ui_state(
            |ui, launcher| draw_settings(ui, launcher, &mut ()),
            launcher,
        )
}

#[test]
fn settings_show_the_stepper_only_with_a_download_source() {
    let mut harness = settings_harness(solo_launcher());
    harness.run();
    assert!(harness.query_by_label("Files at once").is_none());

    let mut launcher = solo_launcher();
    launcher.profile = &DOWNLOADS_SOLO_GAME;
    let mut harness = settings_harness(launcher);
    harness.run();
    harness.get_by_label("Files at once");
}

#[test]
fn cancel_after_a_pause_discards_the_partial_files() {
    let folder = std::env::temp_dir().join("kindred_downloads_cancel_after_pause");
    let part = folder.join("data/core.pak.part");
    std::fs::create_dir_all(part.parent().expect("part has a folder")).expect("folder");
    std::fs::write(&part, b"partial").expect("part written");
    let mut list = three_files();
    list.apply(QueueEvent::Bytes { index: 0, done: 7 }, Instant::now());
    list.apply(state(0, FileState::Paused), Instant::now());

    let mut harness = page_harness(downloads_launcher(list));
    harness.run();
    assert!(
        !harness
            .get_by_label("Cancel")
            .accesskit_node()
            .is_disabled()
    );

    harness.state_mut().downloads.discard_paused(&folder);
    harness.run();
    harness.get_by_label("Cancelled");
    let rows = harness.state().downloads.rows();
    assert_eq!(rows[0].state, FileState::Cancelled);
    assert_eq!(rows[0].done, 0);
    assert!(!part.exists());
    std::fs::remove_dir_all(&folder).expect("folder removed");
}
