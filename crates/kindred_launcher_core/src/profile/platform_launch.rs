use crate::profile::launch_method::EXE_PLACEHOLDER;
use crate::profile::{CustomLaunch, LaunchMethod};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlatformLaunch {
    pub windows: LaunchMethod,
    pub linux: LaunchMethod,
}

impl PlatformLaunch {
    pub fn method_for(&self, windows: bool) -> LaunchMethod {
        if windows {
            self.windows.clone()
        } else {
            self.linux.clone()
        }
    }

    pub fn current(&self) -> LaunchMethod {
        self.method_for(cfg!(windows))
    }
}

pub fn native_exe(args: &[&str], env: &[(&str, &str)]) -> LaunchMethod {
    let mut custom = CustomLaunch::new(EXE_PLACEHOLDER);
    custom.args = args.iter().map(|arg| (*arg).to_owned()).collect();
    custom.env = env
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect();
    LaunchMethod::Custom(custom)
}
