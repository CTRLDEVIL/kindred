use crate::profile::launch_method::EXE_PLACEHOLDER;
use crate::profile::{CustomLaunch, LaunchMethod, WorkingDir};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlatformLaunch {
    pub windows: LaunchMethod,
    pub linux: LaunchMethod,
}

impl PlatformLaunch {
    pub const fn method_for(&self, windows: bool) -> LaunchMethod {
        if windows { self.windows } else { self.linux }
    }

    pub const fn current(&self) -> LaunchMethod {
        self.method_for(cfg!(windows))
    }
}

pub const fn native_exe(
    args: &'static [&'static str],
    env: &'static [(&'static str, &'static str)],
) -> LaunchMethod {
    LaunchMethod::Custom(CustomLaunch {
        program: EXE_PLACEHOLDER,
        args,
        env,
        working_dir: WorkingDir::GameDir,
        prefix_dir: None,
    })
}
