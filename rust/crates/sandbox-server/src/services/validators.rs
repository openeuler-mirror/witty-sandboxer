//! Request validators shared by runtimes (`services/validators.py`).

use chrono::{DateTime, TimeZone, Utc};
use once_cell::sync::Lazy;
use regex::Regex;

use crate::api::error::ApiError;
use crate::api::schema::{CredentialProxyConfig, NetworkPolicy, Ossfs, PlatformSpec, Volume};
use crate::config::EgressConfig;
use crate::services::constants::{SandboxErrorCodes, RESERVED_LABEL_PREFIX};

pub static DNS_SUBDOMAIN_RE: Lazy<Regex> = Lazy::new(|| {
    let label = r"[a-z0-9]([-a-z0-9]*[a-z0-9])?";
    Regex::new(&format!("^(?:{}\\.)*{}$", label, label)).unwrap()
});
pub static LABEL_NAME_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^[A-Za-z0-9]([-A-Za-z0-9_.]*[A-Za-z0-9])?$").unwrap());
pub static LABEL_VALUE_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^([A-Za-z0-9]([-A-Za-z0-9_.]*[A-Za-z0-9])?)?$").unwrap());
pub static HOST_PATH_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^(/|[A-Za-z]:[\\/])").unwrap());
pub static VOLUME_NAME_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^[a-z0-9]([-a-z0-9]*[a-z0-9])?$").unwrap());

fn bad(code: &str, message: impl Into<String>) -> ApiError {
    ApiError::bad_request_with_code(code, message)
}

fn normalize_prefix_path(path: &str) -> String {
    let mut normalized = path.replace('\\', "/");
    if normalized.len() >= 2 && normalized.as_bytes()[1] == b':' {
        let first = normalized[0..1].to_lowercase();
        normalized = format!("{}{}", first, &normalized[1..]);
    }
    if normalized.len() > 1 && normalized.ends_with('/') {
        normalized.pop();
    }
    normalized
}

fn is_valid_label_key(key: &str) -> bool {
    let name = if let Some((prefix, name)) = key.split_once('/') {
        if prefix.is_empty() || name.is_empty() {
            return false;
        }
        if prefix.len() > 253 || !DNS_SUBDOMAIN_RE.is_match(prefix) {
            return false;
        }
        name
    } else {
        key
    };
    name.len() <= 63 && LABEL_NAME_RE.is_match(name)
}

fn is_valid_label_value(value: &str) -> bool {
    value.len() <= 63 && LABEL_VALUE_RE.is_match(value)
}

pub fn ensure_entrypoint(entrypoint: &[String]) -> Result<(), ApiError> {
    if entrypoint.is_empty() {
        return Err(bad(
            SandboxErrorCodes::INVALID_ENTRYPOINT,
            "Entrypoint must contain at least one command.",
        ));
