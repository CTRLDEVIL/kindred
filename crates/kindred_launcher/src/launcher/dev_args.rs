const GUEST_ARGUMENT: &str = "--guest";
const JOIN_ARGUMENT: &str = "--join";
const AUTO_SEAT_ARGUMENT: &str = "--auto-seat";
const AUTO_START_ARGUMENT: &str = "--auto-start";
const DEV_TWO_COPIES_ARGUMENT: &str = "--dev-two-copies";
const UPDATE_NOW_ARGUMENT: &str = "--update-now";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DevArgs {
    pub guest: bool,
    pub join: Option<String>,
    pub auto_seat: bool,
    pub auto_start: bool,
    pub two_copies: bool,
    pub paired: bool,
    pub update_now: bool,
}

impl DevArgs {
    pub fn from_arguments(arguments: &[String]) -> Self {
        let has = |name: &str| arguments.iter().any(|argument| argument == name);
        let join = arguments
            .iter()
            .position(|argument| argument == JOIN_ARGUMENT)
            .and_then(|index| arguments.get(index + 1))
            .cloned();
        Self {
            guest: has(GUEST_ARGUMENT),
            join,
            auto_seat: has(AUTO_SEAT_ARGUMENT),
            auto_start: has(AUTO_START_ARGUMENT),
            two_copies: has(DEV_TWO_COPIES_ARGUMENT),
            paired: false,
            update_now: has(UPDATE_NOW_ARGUMENT),
        }
    }

    pub fn for_host_of_pair() -> Self {
        Self {
            auto_seat: true,
            auto_start: true,
            paired: true,
            ..Self::default()
        }
    }

    pub fn second_launcher_arguments(ticket: &str) -> Vec<String> {
        [GUEST_ARGUMENT, JOIN_ARGUMENT, ticket, AUTO_SEAT_ARGUMENT]
            .map(str::to_owned)
            .to_vec()
    }

    pub fn pair_active(&self) -> bool {
        self.guest || self.paired
    }
}
