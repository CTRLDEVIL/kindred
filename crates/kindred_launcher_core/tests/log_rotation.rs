use kindred_launcher_core::logs::LogWriter;

use crate::scratch::fresh_dir;

fn text_of(dir: &std::path::Path, name: &str) -> Option<String> {
    std::fs::read_to_string(dir.join(name)).ok()
}

#[test]
fn each_start_moves_the_log_down_the_chain_and_keeps_the_five_newest() {
    let dir = fresh_dir("log_rotation_chain");
    for run in 1..=7 {
        let mut writer = LogWriter::start(&dir, "launcher.log", "abc1234").expect("log starts");
        writer
            .write_line(&format!("marker of run {run}"))
            .expect("line writes");
    }
    let expected = [
        ("launcher.log", 7),
        ("launcher.log.1", 6),
        ("launcher.log.2", 5),
        ("launcher.log.3", 4),
        ("launcher.log.4", 3),
    ];
    for (name, run) in expected {
        let text = text_of(&dir, name).unwrap_or_else(|| panic!("{name} is kept"));
        assert!(
            text.contains(&format!("marker of run {run}")),
            "{name}: {text}"
        );
    }
    assert!(text_of(&dir, "launcher.log.5").is_none());
}

#[test]
fn two_launchers_starting_at_once_each_keep_their_own_log() {
    const ROUNDS: usize = 40;
    for round in 0..ROUNDS {
        let dir = fresh_dir(&format!("log_rotation_race_{round}"));
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
        let starters: Vec<_> = ["first", "second"]
            .into_iter()
            .map(|who| {
                let dir = dir.clone();
                let barrier = barrier.clone();
                std::thread::spawn(move || {
                    barrier.wait();
                    let mut writer =
                        LogWriter::start(&dir, "launcher.log", "abc1234").expect("log starts");
                    writer
                        .write_line(&format!("marker of {who}"))
                        .expect("line writes");
                })
            })
            .collect();
        for starter in starters {
            starter.join().expect("starter finishes");
        }
        let newest = text_of(&dir, "launcher.log").expect("the newest log exists");
        let older = text_of(&dir, "launcher.log.1").expect("the older log is kept");
        assert_ne!(newest, older, "round {round}");
        let both = format!("{newest}{older}");
        assert!(both.contains("marker of first"), "round {round}: {both}");
        assert!(both.contains("marker of second"), "round {round}: {both}");
    }
}

#[test]
fn the_log_listing_for_upload_ignores_the_rotation_lock_file() {
    let dir = fresh_dir("log_listing_lock");
    let mut writer = LogWriter::start(&dir, "launcher.log", "abc1234").expect("log starts");
    writer.write_line("a line").expect("line writes");
    assert!(dir.join("launcher.log.lock").is_file());
    let mut names: Vec<String> = kindred_launcher_core::logs::list_log_entries(&dir)
        .into_iter()
        .map(|entry| entry.name)
        .collect();
    names.sort();
    assert_eq!(names, vec!["launcher.log"]);
}
