pub const DEFAULT_GUEST_START_DELAY_SECONDS: f64 = 25.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CopyRole {
    Host,
    Guest,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TwoCopiesSpec {
    pub host_name: &'static str,
    pub guest_name: &'static str,
    pub guest_start_delay_seconds: f64,
    pub host_args: &'static [&'static str],
    pub guest_args: &'static [&'static str],
    pub host_envs: &'static [(&'static str, &'static str)],
    pub guest_envs: &'static [(&'static str, &'static str)],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TwoCopyPorts {
    pub host: u16,
    pub guest: u16,
}

impl TwoCopiesSpec {
    pub const DEFAULT: Self = Self {
        host_name: "Host",
        guest_name: "Guest",
        guest_start_delay_seconds: DEFAULT_GUEST_START_DELAY_SECONDS,
        host_args: &[],
        guest_args: &[],
        host_envs: &[],
        guest_envs: &[],
    };
}
