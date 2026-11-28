#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SetupPhase {
    #[default]
    Idle,
    Running,
    Cancelled,
    Failed,
    Completed,
}
