use kindred_hook::build_gate::PeIdentity;
use kindred_hook::net::LinkFiles;
use kindred_launcher_core::GameProfile;
use kindred_wire::EnvPrefixes;

pub const GAME_FOLDER: &str = "Some Game Folder";

#[derive(Debug)]
pub struct MadeUpGame {
    pub game_id: &'static str,
    pub steam_app_id: &'static str,
}

pub static MADE_UP_GAME: MadeUpGame = MadeUpGame {
    game_id: "made-up",
    steam_app_id: "424242",
};

pub static OTHER_GAME: MadeUpGame = MadeUpGame {
    game_id: "other",
    steam_app_id: "515151",
};

impl GameProfile for MadeUpGame {
    fn game_id(&self) -> &'static str {
        self.game_id
    }

    fn display_name(&self) -> &'static str {
        "Made Up"
    }

    fn steam_app_id(&self) -> &'static str {
        self.steam_app_id
    }

    fn install_folder_name(&self) -> &'static str {
        GAME_FOLDER
    }

    fn exe_names(&self) -> &'static [&'static str] {
        &["MadeUp.exe", "MadeUpCompat.exe"]
    }

    fn supported_exe_builds(&self) -> &'static [PeIdentity] {
        &[]
    }

    fn loader_dll_name(&self) -> &'static str {
        "loader.dll"
    }

    fn hook_dll_name(&self) -> &'static str {
        "made_up_hook.dll"
    }

    fn env_prefixes(&self) -> EnvPrefixes {
        EnvPrefixes {
            current: "MADEUP_",
            legacy: "MADE_UP_OLD_",
        }
    }

    fn link_files(&self) -> LinkFiles {
        LinkFiles {
            config_file_name: "made-up.toml",
            old_config_file_names: &[],
            log_file_name: "made-up.log",
        }
    }
}
