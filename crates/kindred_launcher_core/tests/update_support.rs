use ed25519_dalek::Signer;
use kindred_hook::build_gate::PeIdentity;
use kindred_hook::net::LinkFiles;
use kindred_launcher_core::GameProfile;
use kindred_launcher_core::profile::{GamePayload, PayloadPlace};
use kindred_wire::EnvPrefixes;

use crate::setup_support::{public_key_hex, sha_of, signing_key};

pub const KEY_SEED: u8 = 9;
pub const PAYLOAD_GAME_ID: &str = "payload-game";
pub const TOOL_EXE: &str = "tool.exe";
pub const OVERLAY_DLL: &str = "overlay.dll";
pub const HOOK_DLL: &str = "payload_hook.dll";

pub static PAYLOAD_GAME: PayloadGame = PayloadGame {
    place: PayloadPlace::InWorkDir(""),
};

pub static PAYLOAD_GAMES: [&dyn GameProfile; 1] = [&PAYLOAD_GAME];

#[derive(Debug)]
pub struct PayloadGame {
    pub place: PayloadPlace,
}

pub struct ReleaseFile {
    pub name: &'static str,
    pub kind: &'static str,
    pub platform: &'static str,
    pub game: Option<&'static str>,
    pub listed: Vec<u8>,
    pub served: Vec<u8>,
}

impl GameProfile for PayloadGame {
    fn game_id(&self) -> &'static str {
        PAYLOAD_GAME_ID
    }

    fn display_name(&self) -> &'static str {
        "Payload Game"
    }

    fn steam_app_id(&self) -> &'static str {
        "0"
    }

    fn install_folder_name(&self) -> &'static str {
        "Payload Game"
    }

    fn exe_names(&self) -> &'static [&'static str] {
        &["payload_game.exe"]
    }

    fn supported_exe_builds(&self) -> &'static [PeIdentity] {
        &[]
    }

    fn loader_dll_name(&self) -> &'static str {
        "loader.dll"
    }

    fn hook_dll_name(&self) -> &'static str {
        HOOK_DLL
    }

    fn env_prefixes(&self) -> EnvPrefixes {
        EnvPrefixes {
            current: "PAYLOADGAME_",
            legacy: "PAYLOADGAME_",
        }
    }

    fn link_files(&self) -> LinkFiles {
        LinkFiles {
            config_file_name: "payload.toml",
            old_config_file_names: &[],
            log_file_name: "payload.log",
        }
    }

    fn game_payload(&self) -> Option<GamePayload> {
        Some(GamePayload {
            file_names: &[TOOL_EXE, OVERLAY_DLL],
            place: self.place,
        })
    }
}

impl ReleaseFile {
    pub fn new(name: &'static str, kind: &'static str, bytes: &[u8]) -> Self {
        Self {
            name,
            kind,
            platform: "windows",
            game: Some(PAYLOAD_GAME_ID),
            listed: bytes.to_vec(),
            served: bytes.to_vec(),
        }
    }

    pub fn launcher(bytes: &[u8]) -> Self {
        Self {
            platform: std::env::consts::OS,
            game: None,
            ..Self::new("launcher.bin", "launcher", bytes)
        }
    }
}

pub fn manifest_with(commit: &str, files: &[ReleaseFile], extra: &str) -> Vec<u8> {
    let entries: Vec<String> = files
        .iter()
        .map(|file| {
            let game = file
                .game
                .map(|game| format!(r#","game":"{game}""#))
                .unwrap_or_default();
            format!(
                r#"{{"name":"{}","kind":"{}","platform":"{}"{game},"size":{},"sha256":"{}"}}"#,
                file.name,
                file.kind,
                file.platform,
                file.listed.len(),
                sha_of(&file.listed)
            )
        })
        .collect();
    format!(
        r#"{{"channel":"release","commit":"{commit}","commit_time":200,"version":"v1.0.0"{extra},"files":[{}]}}"#,
        entries.join(",")
    )
    .into_bytes()
}

pub fn release_routes(
    prefix: &str,
    manifest: &[u8],
    files: &[ReleaseFile],
) -> Vec<(String, Vec<u8>)> {
    let mut routes = vec![
        (format!("{prefix}manifest.json"), manifest.to_vec()),
        (
            format!("{prefix}manifest.json.sig"),
            signing_key(KEY_SEED).sign(manifest).to_bytes().to_vec(),
        ),
    ];
    routes.extend(
        files
            .iter()
            .map(|file| (format!("{prefix}{}", file.name), file.served.clone())),
    );
    routes
}

pub fn release_key() -> String {
    public_key_hex(KEY_SEED)
}
