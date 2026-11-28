use std::sync::atomic::AtomicBool;

use crate::prerequisites::{Requirement, Status, install_unless_cancelled, status};
use crate::setup::{
    HttpReleaseSource, PrerequisitesSpec, Reporter, SetupContext, SetupError, SetupStep,
    install_release, release_is_installed, run_command, verify_game_files,
};

const BYTES_UNIT: &str = "bytes";

pub fn run_step(
    step: &SetupStep,
    context: &SetupContext,
    cancel: &AtomicBool,
    reporter: &Reporter,
) -> Result<(), SetupError> {
    match step {
        SetupStep::VerifyGameFiles(spec) => {
            let report = verify_game_files(
                spec,
                &context.game_dir,
                &context.hash_cache_path(),
                cancel,
                reporter,
            )?;
            if report.is_clean() {
                Ok(())
            } else {
                Err(SetupError::GameFiles(report.summary(&spec.version)))
            }
        }
        SetupStep::FetchPrerequisites(spec) => fetch_prerequisites(spec, context, cancel, reporter),
        SetupStep::InstallRelease(spec) => {
            let source = HttpReleaseSource::new(&spec.manifest_url, &context.user_agent);
            install_release(spec, &source, context, cancel, reporter).map(|_| ())
        }
        SetupStep::RunCommand(spec) => run_command(spec, context, cancel, reporter),
    }
}

pub fn step_is_still_done(step: &SetupStep, context: &SetupContext, cancel: &AtomicBool) -> bool {
    match step {
        SetupStep::VerifyGameFiles(_) => {
            run_step(step, context, cancel, &Reporter::silent(step.id())).is_ok()
        }
        SetupStep::FetchPrerequisites(spec) => required(spec).all(|prerequisite| {
            status(prerequisite, &context.prerequisites_dir) == Status::Installed
        }),
        SetupStep::InstallRelease(spec) => release_is_installed(spec, context, cancel),
        SetupStep::RunCommand(spec) => spec
            .done_marker
            .as_ref()
            .is_none_or(|marker| context.game_dir.join(marker).exists()),
    }
}

fn required(spec: &PrerequisitesSpec) -> impl Iterator<Item = &crate::prerequisites::Prerequisite> {
    spec.prerequisites
        .iter()
        .filter(|prerequisite| prerequisite.requirement == Requirement::Required)
}

fn fetch_prerequisites(
    spec: &PrerequisitesSpec,
    context: &SetupContext,
    cancel: &AtomicBool,
    reporter: &Reporter,
) -> Result<(), SetupError> {
    for prerequisite in required(spec) {
        reporter.stage(&prerequisite.id, &prerequisite.title);
        let total = prerequisite.artifact.size;
        install_unless_cancelled(
            prerequisite,
            &context.prerequisites_dir,
            &context.user_agent,
            cancel,
            &mut |written| reporter.progress(Some(&prerequisite.id), written, total, BYTES_UNIT),
        )?;
    }
    Ok(())
}
