use std::io::{self, ErrorKind};

use kindred_launcher_core::install::InstallError;
use kindred_launcher_core::plain_error::{
    ErrorCause, PlainError, cause_of_error, cause_of_text, plain_error, plain_error_with_cause,
};
use kindred_launcher_core::proton::OverrideError;
use kindred_launcher_core::update::UpdateError;

fn io_error(kind: ErrorKind) -> io::Error {
    io::Error::new(kind, "raw detail text 0xDEAD")
}

#[test]
fn a_missing_file_is_named_as_not_found() {
    assert_eq!(
        cause_of_error(&io_error(ErrorKind::NotFound)),
        ErrorCause::FileNotFound
    );
}

#[test]
fn a_refused_write_is_named_as_permission_denied() {
    assert_eq!(
        cause_of_error(&io_error(ErrorKind::PermissionDenied)),
        ErrorCause::PermissionDenied
    );
}

#[test]
fn a_sharing_violation_is_named_as_file_in_use() {
    #[cfg(windows)]
    assert_eq!(
        cause_of_error(&io::Error::from_raw_os_error(32)),
        ErrorCause::FileInUse
    );
    #[cfg(not(windows))]
    assert_eq!(
        cause_of_error(&io::Error::from_raw_os_error(26)),
        ErrorCause::FileInUse
    );
    assert_eq!(
        cause_of_error(&io_error(ErrorKind::ResourceBusy)),
        ErrorCause::FileInUse
    );
}

#[test]
fn a_full_disk_is_named_as_disk_full() {
    assert_eq!(
        cause_of_error(&io_error(ErrorKind::StorageFull)),
        ErrorCause::DiskFull
    );
}

#[test]
fn a_timeout_and_a_refused_connection_are_named_as_network_down() {
    assert_eq!(
        cause_of_error(&io_error(ErrorKind::TimedOut)),
        ErrorCause::NetworkDown
    );
    assert_eq!(
        cause_of_text("error sending request for url (https://example.test)"),
        ErrorCause::NetworkDown
    );
}

#[test]
fn a_server_refusal_is_named_as_a_server_error() {
    assert_eq!(
        cause_of_text("update server refused the request (503)"),
        ErrorCause::ServerAnsweredAnError
    );
}

#[test]
fn a_mismatching_file_is_named_as_a_bad_download() {
    assert_eq!(
        cause_of_text("hook.dll does not match its manifest entry"),
        ErrorCause::BadDownload
    );
}

#[test]
fn text_from_a_stringified_io_error_is_still_classified() {
    assert_eq!(
        cause_of_text("No space left on device (os error 28)"),
        ErrorCause::DiskFull
    );
    assert_eq!(
        cause_of_text("No such file or directory (os error 2)"),
        ErrorCause::FileNotFound
    );
}

#[test]
fn an_unknown_error_gets_the_general_line_pointing_at_the_log() {
    let error = io_error(ErrorKind::Other);
    let plain = plain_error("install the mod", &error);
    assert_eq!(
        plain.player,
        "Could not install the mod. The launcher log has the details."
    );
}

#[test]
fn the_player_text_never_holds_the_raw_error_and_the_detail_does() {
    let error = io_error(ErrorKind::PermissionDenied);
    let plain = plain_error("install the mod", &error);
    assert!(!plain.player.contains("0xDEAD"));
    assert!(plain.player.starts_with("Could not install the mod: "));
    assert_eq!(plain.detail, "install the mod: raw detail text 0xDEAD");
}

#[test]
fn every_cause_has_its_own_player_line() {
    let causes = [
        ErrorCause::FileNotFound,
        ErrorCause::PermissionDenied,
        ErrorCause::FileInUse,
        ErrorCause::DiskFull,
        ErrorCause::NetworkDown,
        ErrorCause::ServerAnsweredAnError,
        ErrorCause::BadDownload,
        ErrorCause::Unknown,
    ];
    let mut lines: Vec<String> = causes
        .iter()
        .map(|cause| plain_error_with_cause("do it", *cause, "x").player)
        .collect();
    lines.sort();
    lines.dedup();
    assert_eq!(lines.len(), causes.len());
}

#[test]
fn text_built_errors_classify_their_detail() {
    let plain = PlainError::from_text("send the logs", "connection timed out");
    assert!(plain.player.contains("internet connection"));
    assert_eq!(plain.detail, "send the logs: connection timed out");
}

#[test]
fn a_server_status_is_never_taken_for_a_file_or_permission_problem() {
    let texts = [
        "http status: 404",
        "http status: 403",
        "http status: 500",
        "update server refused the request (404)",
        "update server refused the request (403)",
        "update server refused the request (500)",
        "the server answered 404",
        "the server answered 403",
        "the server answered 500",
        "HTTP 404: Not Found (https://api.github.com/repos/o/r/actions/runs)",
        "HTTP 403: Forbidden (https://api.github.com/repos/o/r/actions/runs)",
        "HTTP 500: Internal Server Error (https://api.github.com/repos/o/r)",
        "gh: Not Found (HTTP 404)",
        "gh: Resource not accessible by integration (HTTP 403)",
    ];
    for text in texts {
        assert_eq!(
            cause_of_text(text),
            ErrorCause::ServerAnsweredAnError,
            "{text}"
        );
    }
}

#[test]
fn an_install_that_hit_a_permission_error_says_so_without_the_raw_error() {
    let plain = InstallError::Io(io_error(ErrorKind::PermissionDenied)).plain("install the mod");
    assert!(plain.player.starts_with("Could not install the mod: "));
    assert!(plain.player.contains("not allowed"));
    assert!(!plain.player.contains("0xDEAD"));
    assert!(plain.detail.contains("0xDEAD"));
}

#[test]
fn a_foreign_file_in_the_way_keeps_its_own_plain_message() {
    let plain = InstallError::ForeignFileInTheWay.plain("install the mod");
    assert_eq!(plain.player, InstallError::ForeignFileInTheWay.to_string());
    assert!(
        InstallError::CopyMismatch
            .plain("install the mod")
            .player
            .contains("damaged")
    );
}

#[test]
fn the_proton_override_errors_keep_their_plain_messages_and_hide_wine_output() {
    let busy = OverrideError::PrefixBusy.plain("add the Proton DLL override");
    assert_eq!(busy.player, OverrideError::PrefixBusy.to_string());
    let wine = OverrideError::Wine("wine: err:module:0x1234 oops".to_owned())
        .plain("add the Proton DLL override");
    assert!(!wine.player.contains("0x1234"));
    assert!(wine.detail.contains("0x1234"));
}

#[test]
fn update_errors_map_to_network_server_and_bad_download_text() {
    let network =
        UpdateError::Network("dns error for host.test".to_owned()).plain("apply the update");
    let server = UpdateError::ServerRefused(503).plain("apply the update");
    let signature = UpdateError::BadSignature.plain("apply the update");
    let missing = UpdateError::MissingFile("hook.dll".to_owned()).plain("apply the update");
    assert!(network.player.contains("internet connection"));
    assert!(server.player.contains("server answered with an error"));
    assert!(signature.player.contains("damaged"));
    assert_eq!(missing.player, "the update has no hook.dll for this system");
    assert!(network.detail.contains("dns error for host.test"));
    assert!(!network.player.contains("dns error"));
}
