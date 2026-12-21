use crate::log_upload::{
    DEV_LOG_PATH_SEGMENT, UPLOAD_PATH_PREFIX, is_allowed_upload_name, is_valid_install_id,
};
use crate::update::Channel;

pub fn origin_of(url: &str) -> Option<&str> {
    let (scheme, rest) = url.split_once("://")?;
    if scheme != "http" && scheme != "https" {
        return None;
    }
    let host_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    if host_end == 0 {
        return None;
    }
    Some(&url[..scheme.len() + 3 + host_end])
}

pub fn upload_url(update_url: &str, install_id: &str, file_name: &str) -> Option<String> {
    if !is_valid_install_id(install_id) || !is_allowed_upload_name(file_name) {
        return None;
    }
    let origin = origin_of(update_url)?;
    Some(format!(
        "{origin}/{UPLOAD_PATH_PREFIX}/{install_id}/{file_name}"
    ))
}

pub fn dev_logs_url(update_url: &str) -> Option<String> {
    let trimmed = update_url.trim();
    let origin = origin_of(trimmed)?;
    let without_query = trimmed.split(['?', '#']).next().unwrap_or(trimmed);
    let path = &without_query[origin.len()..];
    let base_path = if path.is_empty() || path == "/" {
        ""
    } else if let Some(stripped) = path.strip_suffix('/') {
        stripped
    } else if let Some((parent, _)) = path.rsplit_once('/') {
        parent
    } else {
        ""
    };
    let base_path = base_path.trim_end_matches('/');
    Some(format!("{origin}{base_path}/{DEV_LOG_PATH_SEGMENT}"))
}

pub fn dev_log_upload_enabled(
    dev_build: bool,
    dev_feature: bool,
    channel: Channel,
    update_url: Option<&str>,
) -> bool {
    dev_build
        && dev_feature
        && channel == Channel::Dev
        && update_url.is_some_and(|url| dev_logs_url(url).is_some())
}

pub fn log_upload_offered(update_url: Option<&str>, token: Option<&str>) -> bool {
    let present = |value: Option<&str>| value.is_some_and(|text| !text.trim().is_empty());
    present(update_url) && present(token)
}
