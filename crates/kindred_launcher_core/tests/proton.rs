use std::path::{Path, PathBuf};

use kindred_launcher_core::GameProfile;
use kindred_launcher_core::proton::{
    environ_uses_compat_dir, environ_uses_prefix, exe_defaults_key, find_proton_files_dir,
    key_is_empty, override_is_set, override_key, override_keys, pids_to_stop,
    proton_dir_from_environ, wineserver_of_processes,
};

use crate::made_up_game::MADE_UP_GAME;

#[test]
fn proton_files_dir_is_taken_from_the_config_info_paths() {
    let info = "9.0-4\n1700000000\n/home/u/steam/common/Proton 9.0/files/share/default_pfx/\n";
    assert_eq!(
        find_proton_files_dir(info),
        Some(PathBuf::from("/home/u/steam/common/Proton 9.0/files/"))
    );
    assert_eq!(
        find_proton_files_dir("/opt/proton/files/share/x/"),
        Some(PathBuf::from("/opt/proton/files/"))
    );
    assert_eq!(find_proton_files_dir("no paths here"), None);
}

#[test]
fn a_busy_prefix_is_found_in_a_process_environment() {
    let prefix = Path::new("/compat/pfx");
    let busy = b"HOME=/home/u\0WINEPREFIX=/compat/pfx\0LANG=C\0";
    let other = b"WINEPREFIX=/compat/pfx2\0";
    assert!(environ_uses_prefix(busy, prefix));
    assert!(!environ_uses_prefix(other, prefix));
}

#[test]
fn override_key_targets_the_game_exe_and_detection_reads_wine_output() {
    assert!(override_key(MADE_UP_GAME.exe_names()[0]).ends_with("MadeUp.exe\\DllOverrides"));
    assert!(override_is_set(
        "    xinput9_1_0    REG_SZ    native,builtin"
    ));
    assert!(!override_is_set("    xinput9_1_0    REG_SZ    builtin"));
}

#[test]
fn a_game_with_two_exes_gets_an_override_key_for_each() {
    let keys = override_keys(&MADE_UP_GAME);
    assert_eq!(keys.len(), 2);
    assert!(keys[0].ends_with("AppDefaults\\MadeUp.exe\\DllOverrides"));
    assert!(keys[1].ends_with("AppDefaults\\MadeUpCompat.exe\\DllOverrides"));
}

#[test]
fn a_key_is_empty_when_the_query_prints_only_its_own_line() {
    let key_line = "HKEY_CURRENT_USER\\Software\\Wine\\AppDefaults\\Made Up Game.exe\\DllOverrides";
    assert!(key_is_empty(&format!("\r\n{key_line}\r\n\r\n")));
    assert!(!key_is_empty(&format!(
        "{key_line}\r\n    made_up_loader    REG_SZ    native,builtin\r\n"
    )));
    assert!(!key_is_empty(&format!("{key_line}\r\n{key_line}\\Sub\r\n")));
    assert!(!key_is_empty(""));
}

#[test]
fn the_parent_of_an_override_key_is_the_exes_own_defaults_key() {
    let exe = "Made Up Game.exe";
    assert_eq!(
        format!("{}\\DllOverrides", exe_defaults_key(exe)),
        override_key(exe)
    );
}

const COMPAT: &str = "/steam/steamapps/compatdata/42";

fn fake_process(proc_root: &Path, pid: u32, environ: &str, cmdline: &str) {
    let dir = proc_root.join(pid.to_string());
    std::fs::create_dir_all(&dir).expect("fake process folder");
    std::fs::write(dir.join("environ"), environ.replace('|', "\0")).expect("fake environ");
    std::fs::write(dir.join("cmdline"), cmdline.replace('|', "\0")).expect("fake cmdline");
}

#[test]
fn an_environment_names_the_compat_dir_by_either_variable() {
    let compat = Path::new(COMPAT);
    assert!(environ_uses_compat_dir(
        b"A=1\0STEAM_COMPAT_DATA_PATH=/steam/steamapps/compatdata/42\0",
        compat
    ));
    assert!(environ_uses_compat_dir(
        b"WINEPREFIX=/steam/steamapps/compatdata/42/pfx\0",
        compat
    ));
    assert!(!environ_uses_compat_dir(
        b"STEAM_COMPAT_DATA_PATH=/steam/steamapps/compatdata/421\0",
        compat
    ));
    assert!(!environ_uses_compat_dir(
        b"WINEPREFIX=/steam/steamapps/compatdata/43/pfx\0",
        compat
    ));
}

#[test]
fn only_processes_of_the_games_prefix_or_exe_are_picked_to_stop() {
    let proc_root = crate::scratch::fresh_dir("fake-proc-stop");
    fake_process(
        &proc_root,
        100,
        "STEAM_COMPAT_DATA_PATH=/steam/steamapps/compatdata/42|HOME=/h",
        "proton|run|x",
    );
    fake_process(
        &proc_root,
        101,
        "WINEPREFIX=/steam/steamapps/compatdata/42/pfx",
        "wineserver|-p",
    );
    let exe_cmdline = format!("Z:\\games\\{}|-x", MADE_UP_GAME.exe_names()[0]);
    fake_process(&proc_root, 102, "HOME=/h", &exe_cmdline);
    fake_process(
        &proc_root,
        200,
        "STEAM_COMPAT_DATA_PATH=/steam/steamapps/compatdata/99",
        "proton|run|other",
    );
    fake_process(&proc_root, 201, "HOME=/h", "bash|-l");
    fake_process(
        &proc_root,
        300,
        "STEAM_COMPAT_DATA_PATH=/steam/steamapps/compatdata/42",
        "kindred-launcher",
    );
    std::fs::create_dir_all(proc_root.join("self")).expect("non-pid entry");
    let mut picked = pids_to_stop(&proc_root, Path::new(COMPAT), MADE_UP_GAME.exe_names(), 300);
    picked.sort_unstable();
    assert_eq!(picked, vec![100, 101, 102]);
}

#[test]
fn a_umu_prefix_is_stopped_through_its_wineprefix_and_its_proton_wineserver() {
    let proc_root = crate::scratch::fresh_dir("fake-proc-umu");
    let proton = crate::scratch::fresh_dir("fake-umu-proton");
    let wineserver = proton.join("files/bin/wineserver");
    std::fs::create_dir_all(wineserver.parent().expect("bin folder")).expect("bin folder");
    std::fs::write(&wineserver, b"").expect("fake wineserver");
    let prefix = "/games/solo/prefix";
    let umu_environ = format!(
        "GAMEID=umu-1|WINEPREFIX={prefix}|PROTONPATH={}|HOME=/h",
        proton.display()
    );
    fake_process(
        &proc_root,
        400,
        &umu_environ,
        "umu-run|/games/solo/SoloGame.exe",
    );
    fake_process(
        &proc_root,
        401,
        &format!("WINEPREFIX={prefix}"),
        "wineserver|-p",
    );
    fake_process(
        &proc_root,
        500,
        "WINEPREFIX=/games/other/prefix|PROTONPATH=/nowhere",
        "umu-run|/games/other/Other.exe",
    );
    let mut picked = pids_to_stop(&proc_root, Path::new(prefix), &["SoloGame.exe"], 1);
    picked.sort_unstable();
    assert_eq!(picked, vec![400, 401]);
    assert_eq!(
        wineserver_of_processes(&proc_root, &picked),
        Some(wineserver)
    );
    assert_eq!(wineserver_of_processes(&proc_root, &[500]), None);
}

#[test]
fn the_proton_dir_is_read_from_an_absolute_protonpath_only() {
    assert_eq!(
        proton_dir_from_environ(b"A=1\0PROTONPATH=/opt/GE-Proton9\0"),
        Some(PathBuf::from("/opt/GE-Proton9"))
    );
    assert_eq!(proton_dir_from_environ(b"PROTONPATH=GE-Proton\0"), None);
    assert_eq!(proton_dir_from_environ(b"HOME=/h\0"), None);
}
