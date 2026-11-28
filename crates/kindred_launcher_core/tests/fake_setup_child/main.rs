use std::io::{Read, Write};
use std::time::Duration;

const STUBBORN_SLEEP_SECONDS: u64 = 120;

fn emit(line: &str) {
    let mut out = std::io::stdout().lock();
    writeln!(out, "{line}").expect("stdout writes");
    out.flush().expect("stdout flushes");
}

fn wait_for_stdin_eof() {
    let mut sink = Vec::new();
    let _ = std::io::stdin().read_to_end(&mut sink);
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let mode = arguments.first().map_or("ok", String::as_str);
    emit(r#"{"event":"hello","protocol":1}"#);
    match mode {
        "ok" => {
            emit(r#"{"event":"stage","id":"fetch","title":"Fetching"}"#);
            emit(r#"{"event":"progress","stage":"fetch","done":50,"total":200,"unit":"bytes"}"#);
            emit(r#"{"event":"progress","stage":"fetch","done":200,"total":null,"unit":"bytes"}"#);
            emit(r#"{"event":"log","level":"warn","message":"careful"}"#);
            emit(r#"{"event":"done"}"#);
        }
        "fail" => {
            emit(r#"{"event":"stage","id":"warm","title":"Warming up"}"#);
            emit(r#"{"event":"error","message":"the warm-up failed"}"#);
            std::process::exit(1);
        }
        "garbage" => {
            emit("plain text line");
            emit(r#"{"event":"progress","done":"#);
            emit(r#"{"unrelated":true}"#);
            eprintln!("on stderr");
            emit(r#"{"event":"done"}"#);
        }
        "wait-cancel" => {
            emit(r#"{"event":"progress","stage":"warm","done":1,"total":10,"unit":"items"}"#);
            wait_for_stdin_eof();
            emit(r#"{"event":"cancelled"}"#);
            std::process::exit(2);
        }
        "stubborn" => {
            emit(r#"{"event":"progress","stage":"warm","done":1,"total":10,"unit":"items"}"#);
            std::thread::sleep(Duration::from_secs(STUBBORN_SLEEP_SECONDS));
        }
        "hold" => {
            let pid_file = arguments.get(1).expect("pid file argument");
            std::fs::write(pid_file, std::process::id().to_string()).expect("pid file writes");
            emit(r#"{"event":"stage","id":"fetch","title":"Fetching"}"#);
            emit(r#"{"event":"progress","stage":"fetch","done":1024,"total":4096,"unit":"bytes"}"#);
            emit(r#"{"event":"log","level":"info","message":"hello from the child"}"#);
            std::thread::sleep(Duration::from_secs(STUBBORN_SLEEP_SECONDS));
        }
        "needs-marker" => {
            let marker = arguments.get(1).expect("marker path argument");
            if std::path::Path::new(marker).exists() {
                emit(r#"{"event":"done"}"#);
            } else {
                emit(r#"{"event":"error","message":"marker missing"}"#);
                std::process::exit(1);
            }
        }
        "write-marker" => {
            let marker = arguments.get(1).expect("marker path argument");
            std::fs::write(marker, b"done").expect("marker writes");
            emit(r#"{"event":"done"}"#);
        }
        "fingerprint" => {
            let env: std::collections::HashMap<String, String> = (0..24)
                .map(|index| (format!("KEY_{index}"), format!("value {index}")))
                .collect();
            let step = kindred_launcher_core::setup::SetupStep::RunCommand(
                kindred_launcher_core::setup::CommandSpec {
                    id: "warm".to_owned(),
                    title: "Warm up".to_owned(),
                    program: "umu-run".to_owned(),
                    args: vec!["--flag".to_owned()],
                    env: env.into_iter().collect(),
                    done_marker: Some("marker".to_owned()),
                    done_key: None,
                    wrapper: kindred_launcher_core::setup::CommandWrapper::Inherit,
                },
            );
            emit(&format!("fingerprint {}", step.fingerprint()));
        }
        other => {
            emit(&format!(
                r#"{{"event":"error","message":"unknown mode {other}"}}"#
            ));
            std::process::exit(3);
        }
    }
}
