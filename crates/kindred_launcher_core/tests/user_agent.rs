use kindred_launcher_core::AppIdentity;
use kindred_launcher_core::update::BuildInputs;
use kindred_wire::EnvPrefixes;

use crate::made_up_game::MADE_UP_GAME;

const USER_AGENT_NAME: &str = "made-up-launcher";

static GAMES: [&dyn kindred_launcher_core::GameProfile; 1] = [&MADE_UP_GAME];

fn identity(version: Option<&'static str>) -> AppIdentity {
    AppIdentity {
        display_name: "Made Up",
        launcher_version: "0.0.1",
        app_dir_name: "madeup",
        old_app_dir_names: &[],
        env_prefixes: EnvPrefixes {
            current: "MADEUP_",
            legacy: "MADE_UP_",
        },
        user_agent_name: USER_AGENT_NAME,
        user_reg_backup_suffix: "madeup.bak",
        log_bundle_title: "madeup log bundle",
        github_repo: "nobody/madeup",
        release_update_url: "https://example.invalid/manifest.json",
        update_public_key_hex: "key",
        build_inputs: BuildInputs {
            channel: None,
            version,
            dev_update_url: None,
            dev_log_token: None,
            release_public_key_hex: None,
        },
        build_commit: "abc",
        build_commit_time_text: "today",
        games: &GAMES,
    }
}

#[test]
fn the_user_agent_names_the_app_its_version_and_the_os() {
    let agent = identity(Some("v1.2.3")).user_agent();
    assert_eq!(
        agent,
        format!("{USER_AGENT_NAME}/v1.2.3 ({})", std::env::consts::OS)
    );
}

#[test]
fn a_build_without_a_version_says_so_in_the_user_agent() {
    assert!(
        identity(None)
            .user_agent()
            .starts_with("made-up-launcher/unknown (")
    );
}
