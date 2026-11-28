mod guest_plan;
mod linked_pair;
mod second_launcher;
mod section;
mod spec;
mod start;

pub use guest_plan::{GuestPlan, TwoCopies};
pub use linked_pair::{CopyLink, LinkedPair, open_linked_pair};
pub use section::{draw_two_copies_section, two_copies_shown};
pub use spec::{CopyRole, DEFAULT_GUEST_START_DELAY_SECONDS, TwoCopiesSpec, TwoCopyPorts};
