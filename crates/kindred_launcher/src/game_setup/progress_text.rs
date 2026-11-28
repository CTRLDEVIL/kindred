use std::time::Duration;

const BYTES_UNIT: &str = "bytes";
const BYTE_STEP: f64 = 1024.0;
const BYTE_SUFFIXES: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
const SECONDS_PER_MINUTE: u64 = 60;
const SECONDS_PER_HOUR: u64 = 3600;
const WHOLE_NUMBER_FROM: f64 = 10.0;
const TEXT_SEPARATOR: &str = "  ·  ";
const LEFT_WORD: &str = "left";
const OF_WORD: &str = "of";

pub fn format_bytes(bytes: u64) -> String {
    let mut value = bytes as f64;
    let mut suffix = 0;
    while value >= BYTE_STEP && suffix + 1 < BYTE_SUFFIXES.len() {
        value /= BYTE_STEP;
        suffix += 1;
    }
    if suffix == 0 {
        format!("{bytes} {}", BYTE_SUFFIXES[0])
    } else {
        format!("{value:.1} {}", BYTE_SUFFIXES[suffix])
    }
}

pub fn format_amount(done: u64, total: Option<u64>, unit: &str) -> String {
    let (done_text, total_text, unit_text) = if unit == BYTES_UNIT {
        (format_bytes(done), total.map(format_bytes), String::new())
    } else {
        (
            done.to_string(),
            total.map(|total| total.to_string()),
            format!(" {unit}"),
        )
    };
    match total_text {
        Some(total_text) => format!("{done_text} {OF_WORD} {total_text}{unit_text}"),
        None => format!("{done_text}{unit_text}"),
    }
}

pub fn format_rate(per_second: f64, unit: &str) -> String {
    if unit == BYTES_UNIT {
        return format!("{}/s", format_bytes(per_second as u64));
    }
    if per_second >= WHOLE_NUMBER_FROM {
        format!("{per_second:.0} {unit}/s")
    } else {
        format!("{per_second:.1} {unit}/s")
    }
}

pub fn format_eta(eta: Duration) -> String {
    let seconds = eta.as_secs_f64().ceil() as u64;
    let clock = if seconds >= SECONDS_PER_HOUR {
        format!(
            "{}:{:02}:{:02}",
            seconds / SECONDS_PER_HOUR,
            seconds % SECONDS_PER_HOUR / SECONDS_PER_MINUTE,
            seconds % SECONDS_PER_MINUTE
        )
    } else {
        format!(
            "{}:{:02}",
            seconds / SECONDS_PER_MINUTE,
            seconds % SECONDS_PER_MINUTE
        )
    };
    format!("{clock} {LEFT_WORD}")
}

pub fn join_parts(parts: &[String]) -> String {
    parts.join(TEXT_SEPARATOR)
}
