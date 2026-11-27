#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnvPrefixes {
    pub current: &'static str,
    pub legacy: &'static str,
}
