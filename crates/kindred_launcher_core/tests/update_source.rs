use kindred_launcher_core::update::{
    GITHUB_API_BASE, OwnBuild, UpdateError, UpdateSource, check_for_update, check_source_for_update,
};

use crate::setup_support::serve;
use crate::update_support::{
    PAYLOAD_GAME_ID, ReleaseFile, TOOL_EXE, manifest_with, release_key, release_routes,
};

fn old_build() -> OwnBuild {
    OwnBuild {
        commit: "aaaaaaa".to_owned(),
        commit_time: 100,
        installed_commit: None,
        version: None,
    }
}

fn files() -> Vec<ReleaseFile> {
    vec![
        ReleaseFile::launcher(b"launcher"),
        ReleaseFile::new(TOOL_EXE, "binary", b"tool"),
    ]
}

fn github_server(asset_names: &[&str]) -> String {
    let files = files();
    let manifest = manifest_with("bbbbbbb", &files, "");
    let assets_base = serve(release_routes("/download/v1.0.0/", &manifest, &files));
    let release_json = |base: &str| {
        let assets: Vec<String> = asset_names
            .iter()
            .map(|name| {
                format!(
                    r#"{{"name":"{name}","browser_download_url":"{base}/download/v1.0.0/{name}"}}"#
                )
            })
            .collect();
        format!(r#"{{"tag_name":"v1.0.0","assets":[{}]}}"#, assets.join(","))
    };
    serve(vec![(
        "/repos/owner/app/releases/latest".to_owned(),
        release_json(&assets_base).into_bytes(),
    )])
}

#[test]
fn a_github_source_is_written_as_github_owner_slash_name() {
    assert_eq!(
        UpdateSource::parse(" github:Jooty/vicinity "),
        UpdateSource::GithubLatestRelease {
            api_base: GITHUB_API_BASE.to_owned(),
            repo: "Jooty/vicinity".to_owned(),
        }
    );
    assert_eq!(
        UpdateSource::parse("https://builds.invalid/app/manifest.json"),
        UpdateSource::ManifestUrl("https://builds.invalid/app/manifest.json".to_owned())
    );
}

#[test]
fn the_latest_github_release_is_read_from_its_assets_pinned_to_its_tag() {
    let api = github_server(&[
        "launcher.bin",
        "manifest.json",
        "manifest.json.sig",
        TOOL_EXE,
    ]);
    let update = check_source_for_update(
        &UpdateSource::github_at(&api, "owner/app"),
        &release_key(),
        &old_build(),
        std::env::consts::OS,
        PAYLOAD_GAME_ID,
        "kindred-test",
    )
    .expect("the release is read")
    .expect("the release is newer");
    assert!(
        update.base_url.ends_with("/download/v1.0.0/"),
        "{}",
        update.base_url
    );
    assert!(
        update
            .file_url(TOOL_EXE)
            .contains("/download/v1.0.0/tool.exe")
    );
}

#[test]
fn a_github_release_without_a_manifest_is_reported() {
    let api = github_server(&["launcher.bin"]);
    let error = check_source_for_update(
        &UpdateSource::github_at(&api, "owner/app"),
        &release_key(),
        &old_build(),
        std::env::consts::OS,
        PAYLOAD_GAME_ID,
        "kindred-test",
    )
    .expect_err("no manifest asset");
    assert!(matches!(error, UpdateError::MissingFile(_)), "{error}");
}

#[test]
fn a_repo_that_is_not_owner_slash_name_is_refused_before_any_request() {
    for repo in ["owner", "owner/app/extra", "../app", "owner/"] {
        let error = UpdateSource::github_at("http://127.0.0.1:9", repo)
            .manifest_url("kindred-test")
            .expect_err("the repo is refused");
        assert!(
            matches!(error, UpdateError::BadManifest(_)),
            "{repo}: {error}"
        );
    }
}

#[test]
fn a_static_manifest_url_still_works_as_the_release_source() {
    let files = files();
    let manifest = manifest_with("bbbbbbb", &files, "");
    let base = serve(release_routes("/builds/", &manifest, &files));
    let update = check_for_update(
        &format!("{base}/builds/manifest.json"),
        &release_key(),
        &old_build(),
        std::env::consts::OS,
        PAYLOAD_GAME_ID,
        "kindred-test",
    )
    .expect("the release is read");
    assert!(update.is_some());
    let same = check_for_update(
        &format!("{base}/builds/manifest.json"),
        &release_key(),
        &OwnBuild {
            commit: "bbbbbbb".to_owned(),
            commit_time: 200,
            installed_commit: None,
            version: None,
        },
        std::env::consts::OS,
        PAYLOAD_GAME_ID,
        "kindred-test",
    )
    .expect("the release is read");
    assert!(same.is_none());
}
