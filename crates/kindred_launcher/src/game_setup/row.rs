#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepState {
    Done,
    Running,
    Waiting,
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepRow {
    pub id: String,
    pub title: String,
    pub state: StepState,
}
