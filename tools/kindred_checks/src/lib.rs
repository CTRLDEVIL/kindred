mod comments;
mod source;
mod style;

use std::path::Path;
use std::process::ExitCode;

pub fn run_cli(workspace_root: &Path) -> ExitCode {
    let mut args = std::env::args().skip(1);
    let Some(command) = args.next() else {
        return usage();
    };
    let paths: Vec<String> = args.collect();
    if paths.is_empty() {
        source::enter_workspace_root(workspace_root);
    }
    match command.as_str() {
        "check-style" => report(style::run(&paths)),
        "check-comments" => report(comments::run(&paths)),
        "check" => {
            let style_failed = report(style::run(&paths));
            let comments_failed = report(comments::run(&paths));
            if style_failed == ExitCode::SUCCESS && comments_failed == ExitCode::SUCCESS {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        _ => usage(),
    }
}

fn report(result: Result<Vec<String>, String>) -> ExitCode {
    match result {
        Ok(problems) if problems.is_empty() => ExitCode::SUCCESS,
        Ok(problems) => {
            for problem in &problems {
                println!("{problem}");
            }
            println!("\n{} problem(s).", problems.len());
            ExitCode::FAILURE
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn usage() -> ExitCode {
    eprintln!("usage: cargo xtask <check | check-style | check-comments> [paths...]");
    ExitCode::FAILURE
}
