#[derive(Debug, Clone, PartialEq)]
pub enum RequestStatus {
    Pending { request_id: u32, since_seconds: f64 },
    Done(String),
    Failed(String),
}
