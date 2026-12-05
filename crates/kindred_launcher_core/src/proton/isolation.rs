use std::path::Path;

use crate::proton::WrappedCommand;
use crate::settings::{
    ISOLATE_NETWORK_SETTING_ID, ISOLATION_NAMES_SETTING_ID, SettingField, Settings,
};

pub const ISOLATION_HELPER_NAME: &str = "kindred_isolation_helper";
pub const UMU_RUNTIME_UPDATE_ENV: &str = "UMU_RUNTIME_UPDATE";
const NAMESPACE_PROGRAM: &str = "unshare";
const ROOT_UID: u32 = 0;

pub fn isolation_fields() -> Vec<SettingField> {
    vec![
        SettingField::bool(
            ISOLATE_NETWORK_SETTING_ID,
            "Run the game with no network (loopback only, attempts logged)",
            false,
        ),
        SettingField::text(
            ISOLATION_NAMES_SETTING_ID,
            "Names answered with a loopback address (name=address, * allowed at the front)",
            "",
        ),
    ]
}

/// Wraps `inner` so it runs in a fresh user and network namespace under the helper. The helper is
/// named even when its path is unknown, so a missing one fails the launch rather than starting the
/// game with the network. The name map is passed unparsed: the helper rejects a bad one.
pub fn isolated(
    inner: WrappedCommand,
    helper: Option<&Path>,
    settings: &Settings,
) -> WrappedCommand {
    let (uid, gid) = own_ids();
    let mut args: Vec<String> = [
        "--user",
        "--map-root-user",
        "--net",
        "--mount",
        "--fork",
        "--kill-child",
        "--",
    ]
    .map(str::to_owned)
    .into();
    args.push(helper.map_or_else(
        || ISOLATION_HELPER_NAME.to_owned(),
        |path| path.display().to_string(),
    ));
    args.extend(["--uid".to_owned(), uid.to_string()]);
    args.extend(["--gid".to_owned(), gid.to_string()]);
    args.extend([
        "--names".to_owned(),
        settings
            .text(ISOLATION_NAMES_SETTING_ID)
            .unwrap_or_default()
            .to_owned(),
    ]);
    args.push("--".to_owned());
    args.push(inner.program);
    args.extend(inner.args);
    let mut envs = inner.envs;
    envs.push((UMU_RUNTIME_UPDATE_ENV.to_owned(), "0".to_owned()));
    WrappedCommand {
        program: NAMESPACE_PROGRAM.to_owned(),
        args,
        envs,
    }
}

#[cfg(unix)]
fn own_ids() -> (u32, u32) {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata("/proc/self").map_or((ROOT_UID, ROOT_UID), |meta| (meta.uid(), meta.gid()))
}

#[cfg(not(unix))]
fn own_ids() -> (u32, u32) {
    (ROOT_UID, ROOT_UID)
}
