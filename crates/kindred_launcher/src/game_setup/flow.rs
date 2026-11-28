use std::time::Instant;

use kindred_launcher_core::setup::{
    SetupContext, SetupEvent, SetupOutcome, SetupRunner, SetupState, SetupStep,
};

use crate::game_setup::{
    RateTracker, RecentLog, SetupPhase, StepRow, StepState, format_amount, format_eta, format_rate,
    join_parts, step_word,
};

const WORKER_STOPPED_MESSAGE: &str = "the setup worker stopped unexpectedly";
const FULL_PERCENT: u64 = 100;

#[derive(Default)]
struct StepProgress {
    done: u64,
    total: Option<u64>,
    unit: String,
    rate: RateTracker,
}

#[derive(Default)]
pub struct SetupFlow {
    steps: Vec<SetupStep>,
    rows: Vec<StepRow>,
    phase: SetupPhase,
    runner: Option<SetupRunner>,
    stage_text: Option<String>,
    progress: Option<StepProgress>,
    recent_log: RecentLog,
    cancel_requested: bool,
    launch_due: bool,
}

impl SetupFlow {
    pub fn replace(&mut self, steps: Vec<SetupStep>, saved: &SetupState) {
        if self.runner.is_some() {
            return;
        }
        let settled = matches!(
            self.phase,
            SetupPhase::Cancelled | SetupPhase::Failed | SetupPhase::Completed
        );
        if steps == self.steps && settled {
            return;
        }
        self.rows = steps
            .iter()
            .map(|step| StepRow {
                id: step.id().to_owned(),
                title: step.title().to_owned(),
                state: if saved.is_recorded(step) {
                    StepState::Done
                } else {
                    StepState::Waiting
                },
            })
            .collect();
        self.steps = steps;
        self.phase = SetupPhase::Idle;
        self.clear_progress();
    }

    pub fn needs_setup(&self) -> bool {
        self.rows.iter().any(|row| row.state != StepState::Done)
    }

    pub fn has_steps(&self) -> bool {
        !self.steps.is_empty()
    }

    pub fn steps(&self) -> &[SetupStep] {
        &self.steps
    }

    pub fn rows(&self) -> &[StepRow] {
        &self.rows
    }

    pub fn phase(&self) -> SetupPhase {
        self.phase
    }

    pub fn running(&self) -> bool {
        self.phase == SetupPhase::Running
    }

    pub fn cancel_requested(&self) -> bool {
        self.cancel_requested
    }

    pub fn start(&mut self, context: SetupContext) {
        if self.runner.is_some() || self.steps.is_empty() {
            return;
        }
        self.begin();
        if !self.needs_setup() {
            self.phase = SetupPhase::Completed;
            self.launch_due = true;
            return;
        }
        self.runner = Some(SetupRunner::start(self.steps.clone(), context));
    }

    pub fn skip(&mut self) {
        if self.runner.is_some() {
            return;
        }
        for row in &mut self.rows {
            row.state = StepState::Done;
        }
        self.clear_progress();
        self.phase = SetupPhase::Completed;
        self.launch_due = true;
    }

    fn begin(&mut self) {
        self.cancel_requested = false;
        self.clear_progress();
        self.recent_log.clear();
        for row in &mut self.rows {
            if row.state != StepState::Done {
                row.state = StepState::Waiting;
            }
        }
        self.phase = SetupPhase::Running;
    }

    pub fn cancel(&mut self) {
        if let Some(runner) = &self.runner {
            runner.cancel();
            self.cancel_requested = true;
        }
    }

    pub fn take_launch(&mut self) -> bool {
        std::mem::take(&mut self.launch_due)
    }

    pub fn poll(&mut self) -> Vec<String> {
        let mut lines = Vec::new();
        loop {
            let received = self
                .runner
                .as_ref()
                .map(|runner| runner.events().try_recv());
            let event = match received {
                None | Some(Err(std::sync::mpsc::TryRecvError::Empty)) => break,
                Some(Ok(event)) => event,
                Some(Err(std::sync::mpsc::TryRecvError::Disconnected)) => {
                    SetupEvent::Finished(SetupOutcome::Failed {
                        step_id: String::new(),
                        message: WORKER_STOPPED_MESSAGE.to_owned(),
                    })
                }
            };
            lines.extend(self.apply(event));
        }
        lines
    }

    pub fn apply(&mut self, event: SetupEvent) -> Option<String> {
        self.apply_at(event, Instant::now())
    }

    pub fn apply_at(&mut self, event: SetupEvent, now: Instant) -> Option<String> {
        match event {
            SetupEvent::StepStarted { index, .. } => {
                self.set_state(index, StepState::Running);
                self.phase = SetupPhase::Running;
                self.clear_progress();
                None
            }
            SetupEvent::StepSkipped { index, .. } | SetupEvent::StepFinished { index, .. } => {
                self.set_state(index, StepState::Done);
                self.clear_progress();
                None
            }
            SetupEvent::Stage { title, .. } => {
                self.progress = None;
                self.stage_text = Some(title);
                None
            }
            SetupEvent::Progress {
                done, total, unit, ..
            } => {
                let progress = self.progress.get_or_insert_with(StepProgress::default);
                progress.rate.record(now, done);
                progress.done = done;
                progress.total = total;
                progress.unit = unit;
                None
            }
            SetupEvent::Log {
                step_id,
                level,
                message,
            } => {
                self.recent_log.push(level, &message);
                Some(format!("{step_id}: {message}"))
            }
            SetupEvent::Finished(outcome) => self.finish(outcome),
        }
    }

    pub fn percent(&self) -> u16 {
        let count = self.rows.len() as u64;
        if count == 0 {
            return 0;
        }
        let done = self
            .rows
            .iter()
            .filter(|row| row.state == StepState::Done)
            .count() as u64;
        let current = self
            .progress
            .as_ref()
            .and_then(|progress| {
                progress
                    .total
                    .filter(|total| *total > 0)
                    .map(|total| progress.done.min(total) * FULL_PERCENT / total)
            })
            .unwrap_or(0);
        let overall = (done * FULL_PERCENT + current) / count;
        overall.min(FULL_PERCENT) as u16
    }

    pub fn step_position(&self) -> Option<(usize, usize)> {
        let index = self
            .rows
            .iter()
            .position(|row| row.state == StepState::Running)?;
        Some((index + 1, self.rows.len()))
    }

    pub fn recent_log(&self) -> &RecentLog {
        &self.recent_log
    }

    pub fn progress_detail(&self) -> Option<String> {
        let progress = self.progress.as_ref()?;
        let mut parts = vec![format_amount(progress.done, progress.total, &progress.unit)];
        if let Some(rate) = progress.rate.per_second() {
            parts.push(format_rate(rate, &progress.unit));
        }
        if let Some(total) = progress.total
            && let Some(eta) = progress.rate.eta(progress.done, total)
        {
            parts.push(format_eta(eta));
        }
        Some(join_parts(&parts))
    }

    pub fn stage_label(&self) -> String {
        if let Some(text) = &self.stage_text {
            return text.clone();
        }
        self.rows
            .iter()
            .position(|row| row.state == StepState::Running)
            .and_then(|index| self.steps.get(index))
            .map(|step| step_word(step).to_owned())
            .unwrap_or_default()
    }

    fn finish(&mut self, outcome: SetupOutcome) -> Option<String> {
        if let Some(runner) = self.runner.take() {
            runner.wait();
        }
        self.clear_progress();
        let note = match outcome {
            SetupOutcome::Completed => {
                for row in &mut self.rows {
                    row.state = StepState::Done;
                }
                self.phase = SetupPhase::Completed;
                self.launch_due = true;
                None
            }
            SetupOutcome::Cancelled => {
                self.release_running();
                self.phase = SetupPhase::Cancelled;
                None
            }
            SetupOutcome::Failed { step_id, message } => {
                self.release_running();
                self.fail_row(&step_id, &message);
                self.phase = SetupPhase::Failed;
                Some(format!("{step_id}: {message}"))
            }
        };
        self.cancel_requested = false;
        note
    }

    fn fail_row(&mut self, step_id: &str, message: &str) {
        let target = self
            .rows
            .iter()
            .position(|row| row.id == step_id)
            .or_else(|| {
                self.rows
                    .iter()
                    .position(|row| row.state != StepState::Done)
            });
        if let Some(index) = target {
            self.rows[index].state = StepState::Failed(message.to_owned());
        }
    }

    fn release_running(&mut self) {
        for row in &mut self.rows {
            if row.state == StepState::Running {
                row.state = StepState::Waiting;
            }
        }
    }

    fn set_state(&mut self, index: usize, state: StepState) {
        if let Some(row) = self.rows.get_mut(index) {
            row.state = state;
        }
    }

    fn clear_progress(&mut self) {
        self.stage_text = None;
        self.progress = None;
    }
}
