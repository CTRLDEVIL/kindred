use std::fmt::Debug;
use std::path::{Path, PathBuf};

use kindred_hook::build_gate::PeIdentity;
use kindred_hook::net::LinkFiles;
use kindred_wire::EnvPrefixes;

use crate::banner_art::{ArtFocus, BannerFacts};
use crate::prerequisites::Prerequisite;
use crate::profile::{GamePayload, LaunchMethod, ShadowSpec};
use crate::settings::{SettingField, Settings};
use crate::setup::SetupStep;

const DLL_SUFFIX: &str = ".dll";
const NEUTRAL_ART_FOCUS: ArtFocus = ArtFocus { x: 0.5, y: 0.5 };

pub trait GameProfile: Debug + Sync {
    fn game_id(&self) -> &'static str;
    fn display_name(&self) -> &'static str;
    fn steam_app_id(&self) -> &'static str;
    fn install_folder_name(&self) -> &'static str;
    fn exe_names(&self) -> &'static [&'static str];
    fn supported_exe_builds(&self) -> &'static [PeIdentity];
    fn loader_dll_name(&self) -> &'static str;
    fn hook_dll_name(&self) -> &'static str;
    fn env_prefixes(&self) -> EnvPrefixes;
    fn link_files(&self) -> LinkFiles;

    fn banner(&self) -> BannerFacts {
        BannerFacts {
            tags: &[],
            focus: NEUTRAL_ART_FOCUS,
        }
    }

    fn game_dir_in_legacy_config_field(&self) -> bool {
        false
    }

    fn supports_install(&self) -> bool {
        true
    }

    fn uses_steam(&self) -> bool {
        true
    }

    fn launch_method(&self, _settings: &Settings) -> LaunchMethod {
        LaunchMethod::SteamProton
    }

    fn prerequisites(&self) -> Vec<Prerequisite> {
        Vec::new()
    }

    fn prerequisites_dir(&self, game_dir: &Path, _settings: &Settings) -> PathBuf {
        game_dir.to_path_buf()
    }

    fn download_manifest_url(&self) -> Option<&'static str> {
        None
    }

    fn download_dir(&self, game_dir: &Path, _settings: &Settings) -> PathBuf {
        game_dir.to_path_buf()
    }

    fn settings(&self) -> Vec<SettingField> {
        Vec::new()
    }

    fn game_payload(&self) -> Option<GamePayload> {
        None
    }

    fn game_payload_dirs(&self) -> &'static [&'static str] {
        &[]
    }

    fn shadow_folder(&self) -> Option<ShadowSpec> {
        None
    }

    fn allow_skip_setup(&self) -> bool {
        false
    }

    fn setup(&self, _settings: &Settings) -> Vec<SetupStep> {
        Vec::new()
    }

    fn loader_dll_stem(&self) -> &'static str {
        let name = self.loader_dll_name();
        name.strip_suffix(DLL_SUFFIX).unwrap_or(name)
    }

    fn supports_exe_header(&self, header: &[u8]) -> bool {
        PeIdentity::check_supported(header, self.supported_exe_builds()).is_ok()
    }

    fn marker_files(&self) -> &'static [&'static str] {
        self.exe_names()
    }

    fn is_game_exe(&self, file_name: &str) -> bool {
        self.exe_names().contains(&file_name)
    }

    fn second_copy_env_name(&self, suffix: &str) -> String {
        self.env_prefixes().env_name(suffix)
    }
}
