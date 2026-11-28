use kindred_launcher_core::setup::SetupStep;

use crate::game_setup::{DOWNLOADING_WORD, INSTALLING_WORD, VERIFYING_WORD, WARMING_UP_WORD};

pub fn step_word(step: &SetupStep) -> &'static str {
    match step {
        SetupStep::VerifyGameFiles(_) => VERIFYING_WORD,
        SetupStep::FetchPrerequisites(_) => DOWNLOADING_WORD,
        SetupStep::InstallRelease(_) => INSTALLING_WORD,
        SetupStep::RunCommand(_) => WARMING_UP_WORD,
    }
}
