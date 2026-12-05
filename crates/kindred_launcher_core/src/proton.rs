mod builds;
mod isolation;
#[cfg(target_os = "linux")]
mod isolation_capture;
#[cfg(target_os = "linux")]
mod isolation_dns;
#[cfg(target_os = "linux")]
mod isolation_helper;
mod isolation_names;
#[cfg(target_os = "linux")]
mod isolation_relay;
mod overrides;
mod prefix;
mod stop;
mod umu;

pub use builds::{find_proton_builds, newest_proton_build};
pub use isolation::{
    ISOLATION_HELPER_NAME, LoopbackForward, UMU_RUNTIME_UPDATE_ENV, isolated, isolation_fields,
};
#[cfg(target_os = "linux")]
pub use isolation_capture::{describe_ipv4_packet, describe_ipv6_packet};
#[cfg(target_os = "linux")]
pub use isolation_dns::answer_query;
#[cfg(target_os = "linux")]
pub use isolation_helper::run_isolation_helper;
pub use isolation_names::NameMap;
#[cfg(target_os = "linux")]
pub use isolation_relay::{bridge_socket_to_loopback, forward_loopback_to_socket};
pub use overrides::{
    OverrideError, add_override, exe_defaults_key, key_is_empty, override_is_set, override_key,
    override_keys, remove_empty_override_keys, remove_override,
};
pub use prefix::{environ_uses_prefix, find_proton_files_dir, prefix_is_busy};
pub use stop::{
    environ_uses_compat_dir, pids_to_stop, proton_dir_from_environ, stop_prefix_processes,
    wineserver_in_proton_dir, wineserver_of_processes,
};
pub use umu::{
    GAME_ID_ENV, MANGOHUD_ENV, PROTON_LOG_ENV, PROTON_PATH_ENV, UMU_LATEST_PROTON, UMU_PROGRAM,
    WINE_PREFIX_ENV, WrappedCommand, WrapperContext,
};

pub const DLL_OVERRIDE_VALUE: &str = "native,builtin";
