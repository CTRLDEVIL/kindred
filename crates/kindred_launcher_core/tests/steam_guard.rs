use std::process::{Child, Command};

use kindred_launcher_core::settings::{REFUSE_WITH_STEAM_SETTING_ID, SettingValue, Settings};
use kindred_launcher_core::steam::{
    refuse_with_steam_field, steam_process_in, steam_running_refusal,
};

use crate::scratch::fresh_dir;

fn opted_in(on: bool) -> Settings {
    let stored = std::collections::BTreeMap::from([(
        REFUSE_WITH_STEAM_SETTING_ID.to_owned(),
        SettingValue::Bool(on),
    )]);
    Settings::resolve(&[refuse_with_steam_field()], &stored, "/home/u", None)
}

fn fake_steam_process(dir: &std::path::Path) -> Child {
    let fake = dir.join("steam");
    std::fs::copy("/bin/sleep", &fake).expect("copies sleep");
    Command::new(&fake)
        .arg("30")
        .spawn()
        .expect("fake steam starts")
}

#[test]
fn proc_scan_finds_a_steam_client_but_not_proton_stub_or_other_processes() {
    let proc_root = fresh_dir("steam_guard_proc");
    for (pid, name) in [
        ("10", "bash\n"),
        ("11", "steam.exe\n"),
        ("12", "steamwebhelper\n"),
    ] {
        std::fs::create_dir_all(proc_root.join(pid)).expect("pid dir");
        std::fs::write(proc_root.join(pid).join("comm"), name).expect("comm");
    }
    std::fs::create_dir_all(proc_root.join("self")).expect("non-pid dir");
    assert_eq!(
        steam_process_in(&proc_root).as_deref(),
        Some("steamwebhelper")
    );
    std::fs::remove_dir_all(proc_root.join("12")).expect("remove");
    assert_eq!(steam_process_in(&proc_root), None);
}

#[cfg(target_os = "linux")]
#[test]
fn launch_is_refused_with_a_steam_process_running_only_when_the_profile_opted_in() {
    let dir = fresh_dir("steam_guard_fake");
    let mut steam = fake_steam_process(&dir);
    let refusal = steam_running_refusal(&opted_in(true)).expect("refused");
    assert!(refusal.contains("Steam is running"), "{refusal}");
    assert_eq!(steam_running_refusal(&opted_in(false)), None);
    steam.kill().expect("kills the fake");
    steam.wait().expect("reaps the fake");
}
