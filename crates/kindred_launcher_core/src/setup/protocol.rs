use serde_json::Value;

use crate::setup::LogLevel;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProtocolLine {
    Hello {
        protocol: u64,
    },
    Stage {
        id: String,
        title: String,
    },
    Progress {
        stage: Option<String>,
        done: u64,
        total: Option<u64>,
        unit: String,
    },
    Log {
        level: LogLevel,
        message: String,
    },
    Done,
    Error {
        message: String,
    },
    Cancelled,
    Text(String),
}

pub fn parse_protocol_line(line: &str) -> ProtocolLine {
    let text = || ProtocolLine::Text(line.to_owned());
    let Ok(Value::Object(object)) = serde_json::from_str::<Value>(line) else {
        return text();
    };
    let string = |key: &str| {
        object
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    match object.get("event").and_then(Value::as_str) {
        Some("hello") => ProtocolLine::Hello {
            protocol: object.get("protocol").and_then(Value::as_u64).unwrap_or(0),
        },
        Some("stage") => ProtocolLine::Stage {
            id: string("id"),
            title: string("title"),
        },
        Some("progress") => ProtocolLine::Progress {
            stage: object
                .get("stage")
                .and_then(Value::as_str)
                .map(str::to_owned),
            done: object.get("done").and_then(Value::as_u64).unwrap_or(0),
            total: object.get("total").and_then(Value::as_u64),
            unit: string("unit"),
        },
        Some("log") => ProtocolLine::Log {
            level: match string("level").as_str() {
                "warn" => LogLevel::Warn,
                "error" => LogLevel::Error,
                _ => LogLevel::Info,
            },
            message: string("message"),
        },
        Some("done") => ProtocolLine::Done,
        Some("error") => ProtocolLine::Error {
            message: string("message"),
        },
        Some("cancelled") => ProtocolLine::Cancelled,
        _ => text(),
    }
}
