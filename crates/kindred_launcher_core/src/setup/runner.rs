use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::JoinHandle;

use crate::setup::{
    Reporter, SetupContext, SetupError, SetupEvent, SetupOutcome, SetupState, SetupStep, run_step,
    step_is_still_done,
};

#[derive(Debug)]
pub struct SetupRunner {
    cancel: Arc<AtomicBool>,
    events: Receiver<SetupEvent>,
    worker: JoinHandle<SetupOutcome>,
}

impl SetupRunner {
    pub fn start(steps: Vec<SetupStep>, context: SetupContext) -> Self {
        let cancel = Arc::new(AtomicBool::new(false));
        let (sender, events) = mpsc::channel();
        let worker_cancel = Arc::clone(&cancel);
        let worker = std::thread::spawn(move || {
            let outcome = run_steps(&steps, &context, &worker_cancel, &sender);
            let _ = sender.send(SetupEvent::Finished(outcome.clone()));
            outcome
        });
        Self {
            cancel,
            events,
            worker,
        }
    }

    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    pub fn events(&self) -> &Receiver<SetupEvent> {
        &self.events
    }

    pub fn wait(self) -> SetupOutcome {
        self.worker.join().unwrap_or(SetupOutcome::Failed {
            step_id: String::new(),
            message: "the setup worker stopped unexpectedly".to_owned(),
        })
    }
}

pub fn run_steps(
    steps: &[SetupStep],
    context: &SetupContext,
    cancel: &AtomicBool,
    sender: &Sender<SetupEvent>,
) -> SetupOutcome {
    let state_path = context.state_path();
    let mut state = SetupState::load(&state_path, &context.game_dir);
    for (index, step) in steps.iter().enumerate() {
        let id = step.id().to_owned();
        if cancel.load(Ordering::Relaxed) {
            return SetupOutcome::Cancelled;
        }
        if state.is_recorded(step) {
            if step_is_still_done(step, context, cancel) {
                let _ = sender.send(SetupEvent::StepSkipped { index, id });
                continue;
            }
            if cancel.load(Ordering::Relaxed) {
                return SetupOutcome::Cancelled;
            }
            state.forget(&id);
            let _ = state.save(&state_path);
        }
        let _ = sender.send(SetupEvent::StepStarted {
            index,
            id: id.clone(),
            title: step.title().to_owned(),
        });
        let reporter = Reporter::new(sender.clone(), &id);
        match run_step(step, context, cancel, &reporter) {
            Ok(()) => {
                state.record(step);
                if let Err(error) = state.save(&state_path) {
                    return failed(&id, &error);
                }
                let _ = sender.send(SetupEvent::StepFinished { index, id });
            }
            Err(SetupError::Cancelled) => return SetupOutcome::Cancelled,
            Err(error) => return failed(&id, &error),
        }
    }
    SetupOutcome::Completed
}

fn failed(step_id: &str, error: &SetupError) -> SetupOutcome {
    SetupOutcome::Failed {
        step_id: step_id.to_owned(),
        message: error.to_string(),
    }
}
