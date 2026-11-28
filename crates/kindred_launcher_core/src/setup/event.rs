use std::sync::mpsc::Sender;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogLevel {
    Info,
    Warn,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SetupOutcome {
    Completed,
    Cancelled,
    Failed { step_id: String, message: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SetupEvent {
    StepStarted {
        index: usize,
        id: String,
        title: String,
    },
    StepSkipped {
        index: usize,
        id: String,
    },
    Stage {
        step_id: String,
        stage_id: String,
        title: String,
    },
    Progress {
        step_id: String,
        stage: Option<String>,
        done: u64,
        total: Option<u64>,
        unit: String,
    },
    Log {
        step_id: String,
        level: LogLevel,
        message: String,
    },
    StepFinished {
        index: usize,
        id: String,
    },
    Finished(SetupOutcome),
}

#[derive(Clone, Debug)]
pub struct Reporter {
    sender: Sender<SetupEvent>,
    step_id: String,
}

impl Reporter {
    pub fn new(sender: Sender<SetupEvent>, step_id: &str) -> Self {
        Self {
            sender,
            step_id: step_id.to_owned(),
        }
    }

    pub fn silent(step_id: &str) -> Self {
        Self::new(std::sync::mpsc::channel().0, step_id)
    }

    pub fn send(&self, event: SetupEvent) {
        let _ = self.sender.send(event);
    }

    pub fn stage(&self, stage_id: &str, title: &str) {
        self.send(SetupEvent::Stage {
            step_id: self.step_id.clone(),
            stage_id: stage_id.to_owned(),
            title: title.to_owned(),
        });
    }

    pub fn progress(&self, stage: Option<&str>, done: u64, total: Option<u64>, unit: &str) {
        self.send(SetupEvent::Progress {
            step_id: self.step_id.clone(),
            stage: stage.map(str::to_owned),
            done,
            total,
            unit: unit.to_owned(),
        });
    }

    pub fn log(&self, level: LogLevel, message: &str) {
        self.send(SetupEvent::Log {
            step_id: self.step_id.clone(),
            level,
            message: message.to_owned(),
        });
    }
}
