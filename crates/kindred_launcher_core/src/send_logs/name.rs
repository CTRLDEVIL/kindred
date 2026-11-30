use crate::send_logs::{
    SEND_LOGS_APP_SEGMENT_MAX_CHARS, SEND_LOGS_FILE_SUFFIX, SEND_LOGS_PLAYER_SEGMENT_MAX_CHARS,
    SEND_LOGS_SUFFIX_HEX_CHARS, SEND_LOGS_VERSION_SEGMENT_MAX_CHARS,
};

const FALLBACK_PLAYER_SEGMENT: &str = "player";
const FALLBACK_VERSION_SEGMENT: &str = "dev";

pub fn send_logs_file_name(stamp: &str, player: &str, version: &str, random_hex: &str) -> String {
    let player = clean_segment(player, SEND_LOGS_PLAYER_SEGMENT_MAX_CHARS, false);
    let version = clean_segment(version, SEND_LOGS_VERSION_SEGMENT_MAX_CHARS, true);
    let player = or_fallback(player, FALLBACK_PLAYER_SEGMENT);
    let version = or_fallback(version, FALLBACK_VERSION_SEGMENT);
    let suffix: String = random_hex
        .chars()
        .filter(char::is_ascii_hexdigit)
        .take(SEND_LOGS_SUFFIX_HEX_CHARS)
        .collect();
    format!("{stamp}-{player}-{version}-{suffix}{SEND_LOGS_FILE_SUFFIX}")
}

pub fn send_logs_id(file_name: &str) -> &str {
    file_name
        .strip_suffix(SEND_LOGS_FILE_SUFFIX)
        .unwrap_or(file_name)
}

pub fn send_logs_app_segment(app: &str) -> String {
    or_fallback(
        clean_segment(app, SEND_LOGS_APP_SEGMENT_MAX_CHARS, false),
        "app",
    )
}

pub fn send_logs_url(base: &str, app: &str, file_name: &str) -> String {
    format!(
        "{}/{}/{file_name}",
        base.trim_end_matches('/'),
        send_logs_app_segment(app)
    )
}

fn clean_segment(text: &str, max_chars: usize, keep_dots: bool) -> String {
    let mapped: String = text
        .chars()
        .map(|letter| {
            if letter.is_ascii_alphanumeric() || letter == '_' || (keep_dots && letter == '.') {
                letter
            } else {
                '-'
            }
        })
        .collect();
    let mut collapsed = String::new();
    for letter in mapped.chars() {
        let repeats = matches!(letter, '-' | '.') && collapsed.ends_with(letter);
        if !repeats {
            collapsed.push(letter);
        }
    }
    collapsed
        .trim_matches(['-', '.'])
        .chars()
        .take(max_chars)
        .collect()
}

fn or_fallback(text: String, fallback: &str) -> String {
    if text.is_empty() {
        fallback.to_owned()
    } else {
        text
    }
}
