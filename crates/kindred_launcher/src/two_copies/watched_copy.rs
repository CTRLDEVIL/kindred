use std::collections::VecDeque;
use std::time::Instant;

use kindred_launcher_core::second_copy::{CopyExit, SecondCopy};

const OUTPUT_TAIL_LINES: usize = 3;
const OUTPUT_LINE_PREFIXES: [&str; 2] = ["err: ", "out: "];

pub struct WatchedCopy {
    pub copy: SecondCopy,
    pub started_at: Instant,
    pub tail: VecDeque<String>,
    pub exit: Option<CopyExit>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CopyEnded {
    pub code: Option<i32>,
    pub seconds: f64,
    pub tail: Vec<String>,
}

impl WatchedCopy {
    pub fn new(copy: SecondCopy) -> Self {
        Self {
            copy,
            started_at: Instant::now(),
            tail: VecDeque::new(),
            exit: None,
        }
    }

    pub fn take_new_lines(&mut self) -> Vec<String> {
        let output = self.copy.take_output();
        for line in &output.lines {
            remember_output_line(&mut self.tail, line);
        }
        if output.exit.is_some() {
            self.exit = output.exit;
        }
        output.lines
    }

    pub fn ended(&self) -> Option<CopyEnded> {
        self.exit.map(|exit| CopyEnded {
            code: exit.code,
            seconds: exit.seconds,
            tail: self.tail.iter().cloned().collect(),
        })
    }

    pub fn seconds_running(&self) -> f64 {
        self.started_at.elapsed().as_secs_f64()
    }
}

impl CopyEnded {
    pub fn describe(&self) -> String {
        let how = self
            .code
            .map_or_else(|| "killed".to_owned(), |code| format!("code {code}"));
        let last = self
            .tail
            .last()
            .map(|line| format!(": {line}"))
            .unwrap_or_default();
        format!("exited after {:.0} s ({how}){last}", self.seconds)
    }
}

pub fn remember_output_line(tail: &mut VecDeque<String>, line: &str) {
    let Some(text) = OUTPUT_LINE_PREFIXES
        .iter()
        .find_map(|prefix| line.strip_prefix(prefix))
    else {
        return;
    };
    let text = text.trim();
    if text.is_empty() {
        return;
    }
    if tail.len() == OUTPUT_TAIL_LINES {
        tail.pop_front();
    }
    tail.push_back(text.to_owned());
}
