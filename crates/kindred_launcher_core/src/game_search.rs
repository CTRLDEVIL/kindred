mod roots;
mod scan;

pub use roots::likely_search_roots;
pub use scan::{SearchLimits, SearchOutcome, search_for_game};

pub const SEARCH_BUDGET_SECONDS: u64 = 20;
pub const SEARCH_MAX_DEPTH: usize = 6;
pub const SEARCH_MAX_FOUND: usize = 5;
