use crate::self_check::{SELF_CHECK_MISSING_EXIT_CODE, SELF_CHECK_READY_EXIT_CODE};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckLine {
    pub label: String,
    pub text: String,
    pub ok: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckSection {
    pub title: String,
    pub lines: Vec<CheckLine>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SelfCheckReport {
    pub sections: Vec<CheckSection>,
}

impl SelfCheckReport {
    pub fn section(&mut self, title: impl Into<String>) -> &mut CheckSection {
        self.sections.push(CheckSection {
            title: title.into(),
            lines: Vec::new(),
        });
        let last = self.sections.len() - 1;
        &mut self.sections[last]
    }

    pub fn ready(&self) -> bool {
        self.sections
            .iter()
            .all(|section| section.lines.iter().all(|line| line.ok))
    }

    pub fn exit_code(&self) -> i32 {
        if self.ready() {
            SELF_CHECK_READY_EXIT_CODE
        } else {
            SELF_CHECK_MISSING_EXIT_CODE
        }
    }

    pub fn problems(&self) -> Vec<String> {
        self.sections
            .iter()
            .flat_map(|section| {
                section
                    .lines
                    .iter()
                    .filter(|line| !line.ok)
                    .map(|line| format!("{}: {}: {}", section.title, line.label, line.text))
            })
            .collect()
    }

    pub fn render(&self) -> String {
        let mut text = String::new();
        for section in &self.sections {
            text.push_str(&format!("[{}]\n", section.title));
            for line in &section.lines {
                let mark = if line.ok { "ok  " } else { "MISS" };
                text.push_str(&format!("  {mark} {}: {}\n", line.label, line.text));
            }
        }
        text.push_str(if self.ready() {
            "ready\n"
        } else {
            "not ready\n"
        });
        text
    }
}

impl CheckSection {
    pub fn line(&mut self, label: &str, text: impl Into<String>, ok: bool) {
        self.lines.push(CheckLine {
            label: label.to_owned(),
            text: text.into(),
            ok,
        });
    }
}
