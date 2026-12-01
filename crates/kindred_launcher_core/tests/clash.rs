use kindred_launcher_core::install::{ModStatus, proxy_dlls_in_the_way};

fn found(names: &[&str], loader: &str, status: ModStatus) -> Vec<String> {
    proxy_dlls_in_the_way(names, loader, status)
}

#[test]
fn a_folder_with_no_proxy_dll_has_nothing_in_the_way() {
    let names = ["Game.exe", "data.pak", "readme.txt", "mylib.dll"];
    assert!(found(&names, "dinput8.dll", ModStatus::NotInstalled).is_empty());
}

#[test]
fn one_proxy_dll_is_named() {
    let names = ["Game.exe", "dxgi.dll"];
    assert_eq!(
        found(&names, "dinput8.dll", ModStatus::Current),
        vec!["dxgi.dll"]
    );
}

#[test]
fn several_proxy_dlls_are_all_named_in_order() {
    let names = [
        "winmm.dll",
        "Game.exe",
        "d3d11.dll",
        "dsound.dll",
        "version.dll",
    ];
    assert_eq!(
        found(&names, "dinput8.dll", ModStatus::NotInstalled),
        vec!["d3d11.dll", "dsound.dll", "version.dll", "winmm.dll"]
    );
}

#[test]
fn letter_case_does_not_hide_a_proxy_dll() {
    let names = ["DXGI.DLL", "WinHTTP.dll"];
    assert_eq!(
        found(&names, "dinput8.dll", ModStatus::NotInstalled),
        vec!["DXGI.DLL", "WinHTTP.dll"]
    );
}

#[test]
fn a_name_that_only_starts_like_a_proxy_dll_is_not_one() {
    let names = ["dxgi.dll.bak", "dxgi_old.dll", "xinput1_2.dll"];
    assert!(found(&names, "dinput8.dll", ModStatus::NotInstalled).is_empty());
}

#[test]
fn our_own_loader_is_left_out_when_it_is_current_or_outdated() {
    let names = ["dinput8.dll", "dxgi.dll"];
    for status in [ModStatus::Current, ModStatus::Outdated] {
        assert_eq!(found(&names, "dinput8.dll", status), vec!["dxgi.dll"]);
    }
    assert_eq!(
        found(&["DInput8.DLL"], "dinput8.dll", ModStatus::Current),
        Vec::<String>::new()
    );
}

#[test]
fn a_foreign_file_at_our_loader_name_is_listed() {
    let names = ["dinput8.dll"];
    assert_eq!(
        found(&names, "dinput8.dll", ModStatus::Foreign),
        vec!["dinput8.dll"]
    );
}

#[test]
fn the_folder_listing_holds_files_only() {
    let dir = crate::scratch::fresh_dir("clash_listing");
    std::fs::write(dir.join("dxgi.dll"), b"x").unwrap();
    std::fs::create_dir(dir.join("winmm.dll")).unwrap();
    let mut names = kindred_launcher_core::install::file_names_in(&dir);
    names.sort();
    assert_eq!(names, vec!["dxgi.dll"]);
    assert!(kindred_launcher_core::install::file_names_in(&dir.join("missing")).is_empty());
}
