mod guest_plan;
mod section;
mod spec;
mod start;

pub use guest_plan::{GuestPlan, TwoCopies};
pub use section::{draw_two_copies_section, two_copies_shown};
pub use spec::{DEFAULT_GUEST_START_DELAY_SECONDS, TwoCopiesSpec, TwoCopyPorts};
