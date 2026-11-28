#[macro_export]
macro_rules! build_inputs {
    () => {
        $crate::update::BuildInputs {
            channel: ::core::option_env!("KINDRED_BUILD_CHANNEL"),
            version: ::core::option_env!("KINDRED_BUILD_VERSION"),
            dev_update_url: ::core::option_env!("KINDRED_BUILD_DEV_UPDATE_URL"),
            dev_log_token: ::core::option_env!("KINDRED_BUILD_DEV_LOG_TOKEN"),
            release_public_key_hex: ::core::option_env!("KINDRED_BUILD_RELEASE_PUBLIC_KEY_HEX"),
        }
    };
}

#[macro_export]
macro_rules! build_commit {
    () => {
        match ::core::option_env!("KINDRED_BUILD_COMMIT") {
            Some(commit) => commit,
            None => "unknown",
        }
    };
}

#[macro_export]
macro_rules! build_commit_time {
    () => {
        match ::core::option_env!("KINDRED_BUILD_COMMIT_TIME") {
            Some(commit_time) => commit_time,
            None => "0",
        }
    };
}
