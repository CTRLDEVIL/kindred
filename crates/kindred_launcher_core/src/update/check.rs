use crate::update::fetch::{base_url_of, http_get};
use crate::update::files::with_query;
use crate::update::{
    MANIFEST_SIGNATURE_SUFFIX, MAX_MANIFEST_BYTES, Manifest, OwnBuild, UpdateError, UpdatePlan,
    UpdateSource, is_newer, parse_manifest, pick_files, verify_manifest_signature,
};

const SIGNATURE_MAX_BYTES: u64 = 256;
const BUILD_QUERY_KEY: &str = "build";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvailableUpdate {
    pub manifest: Manifest,
    pub plan: UpdatePlan,
    pub base_url: String,
    pub user_agent: String,
}

impl AvailableUpdate {
    pub fn file_url(&self, name: &str) -> String {
        with_query(
            &format!("{}{name}", self.base_url),
            BUILD_QUERY_KEY,
            &self.manifest.commit,
        )
    }
}

pub fn check_for_update(
    source: &str,
    public_key_hex: &str,
    own: &OwnBuild,
    platform: &str,
    default_game_id: &str,
    user_agent: &str,
) -> Result<Option<AvailableUpdate>, UpdateError> {
    check_source_for_update(
        &UpdateSource::parse(source),
        public_key_hex,
        own,
        platform,
        default_game_id,
        user_agent,
    )
}

pub fn check_source_for_update(
    source: &UpdateSource,
    public_key_hex: &str,
    own: &OwnBuild,
    platform: &str,
    default_game_id: &str,
    user_agent: &str,
) -> Result<Option<AvailableUpdate>, UpdateError> {
    let release = fetch_release(
        source,
        public_key_hex,
        platform,
        default_game_id,
        user_agent,
    )?;
    Ok(is_newer(own, &release.manifest).then_some(release))
}

pub fn fetch_release(
    source: &UpdateSource,
    public_key_hex: &str,
    platform: &str,
    default_game_id: &str,
    user_agent: &str,
) -> Result<AvailableUpdate, UpdateError> {
    let manifest_url = source.manifest_url(user_agent)?;
    let manifest_bytes = http_get(&manifest_url, MAX_MANIFEST_BYTES, user_agent)?;
    let signature_url = format!("{manifest_url}{MANIFEST_SIGNATURE_SUFFIX}");
    let signature_bytes = http_get(&signature_url, SIGNATURE_MAX_BYTES, user_agent)?;
    verify_manifest_signature(&manifest_bytes, &signature_bytes, public_key_hex)?;
    let manifest = parse_manifest(&manifest_bytes)?;
    let plan = pick_files(&manifest, platform, default_game_id)?;
    Ok(AvailableUpdate {
        manifest,
        plan,
        base_url: base_url_of(&manifest_url).to_owned(),
        user_agent: user_agent.to_owned(),
    })
}
