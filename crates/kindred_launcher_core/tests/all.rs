#[path = "channel.rs"]
mod channel;
#[path = "clash.rs"]
mod clash;
#[path = "config_dir_env.rs"]
mod config_dir_env;
#[path = "copy_feedback.rs"]
mod copy_feedback;
#[path = "custom_launch.rs"]
mod custom_launch;
#[path = "dev_log_upload.rs"]
mod dev_log_upload;
#[path = "download.rs"]
mod download;
#[path = "download_manifest.rs"]
mod download_manifest;
#[path = "download_queue.rs"]
mod download_queue;
#[path = "download_support/mod.rs"]
mod download_support;
#[path = "game_search.rs"]
mod game_search;
#[cfg(target_os = "linux")]
#[path = "isolated_launch.rs"]
mod isolated_launch;
#[path = "launch_wrapper.rs"]
mod launch_wrapper;
#[path = "log_rotation.rs"]
mod log_rotation;
#[path = "log_upload.rs"]
mod log_upload;
#[path = "made_up_game.rs"]
mod made_up_game;
#[path = "motion.rs"]
mod motion;
#[path = "own_dll.rs"]
mod own_dll;
#[path = "plain_error.rs"]
mod plain_error;
#[path = "platform_launch.rs"]
mod platform_launch;
#[path = "prerequisites.rs"]
mod prerequisites;
#[path = "proton.rs"]
mod proton;
#[path = "run_state.rs"]
mod run_state;
#[path = "run_state_child.rs"]
mod run_state_child;
#[path = "scratch/mod.rs"]
mod scratch;
#[path = "seat_art.rs"]
mod seat_art;
#[path = "self_check.rs"]
mod self_check;
#[path = "send_logs.rs"]
mod send_logs;
#[path = "setup_command.rs"]
mod setup_command;
#[path = "setup_fingerprint.rs"]
mod setup_fingerprint;
#[path = "setup_release.rs"]
mod setup_release;
#[path = "setup_runner.rs"]
mod setup_runner;
#[path = "setup_support/mod.rs"]
mod setup_support;
#[path = "setup_verify.rs"]
mod setup_verify;
#[path = "shadow_folder.rs"]
mod shadow_folder;
#[path = "steam_discovery.rs"]
mod steam_discovery;
#[path = "steam_guard.rs"]
mod steam_guard;
#[path = "steam_launch.rs"]
mod steam_launch;
#[path = "update_changes.rs"]
mod update_changes;
#[path = "update_installed.rs"]
mod update_installed;
#[path = "update_payload.rs"]
mod update_payload;
#[path = "update_source.rs"]
mod update_source;
#[path = "update_support.rs"]
mod update_support;
#[path = "user_agent.rs"]
mod user_agent;
#[path = "vdf.rs"]
mod vdf;
#[path = "wine_path.rs"]
mod wine_path;
