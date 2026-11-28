use std::collections::VecDeque;

use kindred_launcher_core::setup::LogLevel;

const RECENT_LOG_LINES: usize = 5;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogLine {
    pub level: LogLevel,
    pub text: String,
}

#[derive(Clone, Debug, Default)]
pub struct RecentLog {
    lines: VecDeque<LogLine>,
}

impl RecentLog {
    pub fn push(&mut self, level: LogLevel, text: &str) {
        if text.trim().is_empty() {
            return;
        }
        if self.lines.len() == RECENT_LOG_LINES {
            self.lines.pop_front();
        }
        self.lines.push_back(LogLine {
            level,
            text: text.to_owned(),
        });
    }

    pub fn clear(&mut self) {
        self.lines.clear();
    }

    pub fn lines(&self) -> impl Iterator<Item = &LogLine> {
        self.lines.iter()
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }
}
