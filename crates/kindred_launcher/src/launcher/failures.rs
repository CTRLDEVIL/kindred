use kindred_launcher_core::logs::LogWriter;
use kindred_launcher_core::plain_error::PlainError;

const MAX_KEPT_DETAILS: usize = 400;

/// Log lines with the raw details of the failures among them: each detail is keyed by the index of the
/// player's line it explains.
#[derive(Debug, Clone, Default)]
pub struct FailureLines {
    pub lines: Vec<String>,
    pub details: Vec<(usize, String)>,
}

impl FailureLines {
    pub fn line(&mut self, text: impl Into<String>) {
        self.lines.push(text.into());
    }

    pub fn failure(&mut self, plain: PlainError) {
        self.details.push((self.lines.len(), plain.detail));
        self.lines.push(plain.player);
    }

    pub fn append(&mut self, other: FailureLines) {
        let offset = self.lines.len();
        self.lines.extend(other.lines);
        self.details.extend(
            other
                .details
                .into_iter()
                .map(|(index, text)| (index + offset, text)),
        );
    }
}

/// The raw details behind the plain failure lines in the launcher's log. The player sees only the plain line;
/// the log file gets each detail just before it.
#[derive(Debug, Default)]
pub struct FailureLog {
    details: Vec<(usize, String)>,
    written: usize,
}

impl FailureLog {
    pub fn record(&mut self, log: &mut Vec<String>, plain: PlainError) {
        self.details.push((log.len(), plain.detail));
        log.push(plain.player);
    }

    pub fn record_detail(&mut self, log: &[String], detail: String) {
        self.details.push((log.len(), detail));
    }

    pub fn record_lines(&mut self, log: &mut Vec<String>, lines: FailureLines) {
        let offset = log.len();
        log.extend(lines.lines);
        self.details.extend(
            lines
                .details
                .into_iter()
                .map(|(index, text)| (index + offset, text)),
        );
    }

    pub fn take_details(&mut self) -> Vec<(usize, String)> {
        self.written = 0;
        std::mem::take(&mut self.details)
    }

    pub fn details(&self) -> Vec<String> {
        self.details.iter().map(|(_, text)| text.clone()).collect()
    }

    pub fn write_details_before(&mut self, writer: &mut LogWriter, line_index: usize) {
        while let Some((index, text)) = self.details.get(self.written)
            && *index <= line_index
        {
            let _ = writer.write_line(&format!("detail: {text}"));
            self.written += 1;
        }
    }

    /// Follows the log as its oldest `dropped_lines` are dropped, and forgets the oldest details already
    /// written once more than a bounded number are kept.
    pub fn drop_old_details(&mut self, dropped_lines: usize) {
        let written = self.written;
        for (index, _) in &mut self.details {
            *index = index.saturating_sub(dropped_lines);
        }
        if written > MAX_KEPT_DETAILS {
            let extra = written - MAX_KEPT_DETAILS;
            self.details.drain(..extra);
            self.written -= extra;
        }
    }
}
