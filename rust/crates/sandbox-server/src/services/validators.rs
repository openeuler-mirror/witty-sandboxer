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
    }
    Ok(())
}

pub fn ensure_metadata_labels(
    metadata: Option<&std::collections::BTreeMap<String, String>>,
) -> Result<(), ApiError> {
    let Some(metadata) = metadata else {
        return Ok(());
    };
    for (key, value) in metadata {
        if key.starts_with(RESERVED_LABEL_PREFIX) {
            return Err(bad(
                SandboxErrorCodes::INVALID_METADATA_LABEL,
                format!(
                    "Metadata key '{key}' uses the reserved prefix '{RESERVED_LABEL_PREFIX}'. \
                     Keys under this prefix are managed by the system and cannot be set via metadata."
                ),
            ));
        }
        if !is_valid_label_key(key) {
            return Err(bad(
                SandboxErrorCodes::INVALID_METADATA_LABEL,
                format!("Metadata key '{key}' is invalid: must be a name or DNS-subdomain/name."),
            ));
        }
        if !is_valid_label_value(value) {
            return Err(bad(
                SandboxErrorCodes::INVALID_METADATA_LABEL,
                format!(
                    "Metadata value '{value}' is invalid: must be 63 characters or less and \
                     contain only alphanumeric, '-', '_', or '.' characters."
                ),
            ));
        }
    }
    Ok(())
}

pub fn ensure_future_expiration(expires_at: DateTime<Utc>) -> Result<DateTime<Utc>, ApiError> {
    if expires_at <= Utc::now() {
        return Err(bad(
            SandboxErrorCodes::INVALID_EXPIRATION,
            "New expiration time must be in the future.",
        ));
    }
    Ok(expires_at)
}

pub fn ensure_valid_port(port: u16) -> Result<(), ApiError> {
    if port < 1 {
        return Err(bad(
            SandboxErrorCodes::INVALID_PORT,
            "Port must be between 1 and 65535.",
        ));
    }
    Ok(())
}

pub fn calculate_expiration_or_raise(
    created_at: DateTime<Utc>,
    timeout_seconds: i64,
) -> Result<DateTime<Utc>, ApiError> {
    let secs = chrono::Duration::try_seconds(timeout_seconds).ok_or_else(|| {
        bad(
            SandboxErrorCodes::INVALID_PARAMETER,
            format!("Sandbox timeout {timeout_seconds}s is too large to represent safely."),
        )
    })?;
    created_at.checked_add_signed(secs).ok_or_else(|| {
        bad(
            SandboxErrorCodes::INVALID_PARAMETER,
            format!("Sandbox timeout {timeout_seconds}s is too large to represent safely."),
        )
    })
}

pub fn ensure_timeout_within_limit(
    timeout_seconds: Option<i64>,
    max_timeout_seconds: Option<i64>,
) -> Result<(), ApiError> {
    let Some(timeout) = timeout_seconds else {
        return Ok(());
    };
    calculate_expiration_or_raise(Utc::now(), timeout)?;
    if let Some(max) = max_timeout_seconds {
        if timeout > max {
            return Err(bad(
                SandboxErrorCodes::INVALID_PARAMETER,
                format!("Sandbox timeout {timeout}s exceeds configured maximum of {max}s."),
            ));
        }
    }
    Ok(())
}

/// Validate and normalize platform os/arch in place.
pub fn ensure_platform_valid(platform: &mut PlatformSpec) -> Result<(), ApiError> {
    let supported_os = ["linux", "windows"];
    let supported_arch = ["amd64", "arm64"];
    let os = platform.os.trim().to_lowercase();
    let arch = platform.arch.trim().to_lowercase();
    if !supported_os.contains(&os.as_str()) {
        return Err(bad(
            SandboxErrorCodes::INVALID_PARAMETER,
            format!("Unsupported platform.os '{}'.", platform.os),
        ));
    }
    if !supported_arch.contains(&arch.as_str()) {
        return Err(bad(
            SandboxErrorCodes::INVALID_PARAMETER,
            format!("Unsupported platform.arch '{}'.", platform.arch),
        ));
    }
    platform.os = os;
    platform.arch = arch;
    Ok(())
}

pub fn ensure_valid_volume_name(name: &str) -> Result<(), ApiError> {
    if name.is_empty() {
        return Err(bad(
            SandboxErrorCodes::INVALID_VOLUME_NAME,
            "Volume name cannot be empty.",
        ));
    }
    if name.len() > 63 {
        return Err(bad(
            SandboxErrorCodes::INVALID_VOLUME_NAME,
            format!("Volume name '{name}' exceeds maximum length of 63 characters."),
        ));
    }
    if !VOLUME_NAME_RE.is_match(name) {
        return Err(bad(
            SandboxErrorCodes::INVALID_VOLUME_NAME,
            format!("Volume name '{name}' is not a valid DNS label."),
        ));
    }
    Ok(())
}

pub fn ensure_valid_mount_path(mount_path: &str) -> Result<(), ApiError> {
    if mount_path.is_empty() {
        return Err(bad(
            SandboxErrorCodes::INVALID_MOUNT_PATH,
            "Mount path cannot be empty.",
        ));
    }
    if !mount_path.starts_with('/') {
        return Err(bad(
            SandboxErrorCodes::INVALID_MOUNT_PATH,
            format!("Mount path '{mount_path}' must be an absolute path starting with '/'."),
        ));
    }
    Ok(())
}

pub fn ensure_valid_sub_path(sub_path: Option<&str>) -> Result<(), ApiError> {
    let Some(sub_path) = sub_path else {
        return Ok(());
    };
    if sub_path.is_empty() {
        return Ok(());
    }
    if sub_path.starts_with('/') {
        return Err(bad(
            SandboxErrorCodes::INVALID_SUB_PATH,
            format!("SubPath '{sub_path}' must be a relative path, not absolute."),
        ));
    }
    for part in sub_path.split('/') {
        if part == ".." {
            return Err(bad(
                SandboxErrorCodes::INVALID_SUB_PATH,
                format!("SubPath '{sub_path}' contains path traversal '..' which is not allowed."),
            ));
        }
    }
    Ok(())
}

pub fn ensure_valid_host_path(path: &str, allowed_prefixes: Option<&[String]>) -> Result<(), ApiError> {
    if path.is_empty() {
        return Err(bad(
            SandboxErrorCodes::INVALID_HOST_PATH,
            "Host path cannot be empty.",
        ));
    }
    if !HOST_PATH_RE.is_match(path) {
        return Err(bad(
            SandboxErrorCodes::INVALID_HOST_PATH,
            format!("Host path '{path}' must be an absolute path."),
        ));
    }

    let fwd = path.replace('\\', "/");
    let is_drive = fwd.len() >= 2 && fwd.as_bytes()[1] == b':';
    let tail = if is_drive { &fwd[2..] } else { fwd.as_str() };

    if tail.contains("/..") {
        return Err(bad(
            SandboxErrorCodes::INVALID_HOST_PATH,
            format!("Host path '{path}' contains path traversal component '..'."),
        ));
    }
    if tail.contains("//") || (tail.len() > 1 && tail.ends_with('/')) {
        return Err(bad(
            SandboxErrorCodes::INVALID_HOST_PATH,
            format!("Host path '{path}' is not normalized. Remove redundant slashes."),
        ));
    }

    if let Some(prefixes) = allowed_prefixes {
        let norm_path = normalize_prefix_path(path);
        let allowed = prefixes.iter().any(|prefix| {
            let p = normalize_prefix_path(prefix);
            norm_path == p || norm_path.starts_with(&format!("{p}/"))
        });
        if !allowed {
            return Err(bad(
                SandboxErrorCodes::HOST_PATH_NOT_ALLOWED,
                format!("Host path '{path}' is not under any allowed prefix."),
            ));
        }
    }
    Ok(())
}

pub fn ensure_valid_pvc_name(claim_name: &str) -> Result<(), ApiError> {
    if claim_name.is_empty() {
        return Err(bad(
            SandboxErrorCodes::INVALID_PVC_NAME,
            "PVC claim name cannot be empty.",
        ));
    }
    if claim_name.len() > 253 {
        return Err(bad(
            SandboxErrorCodes::INVALID_PVC_NAME,
            format!("PVC claim name '{claim_name}' exceeds maximum length of 253 characters."),
        ));
    }
    if !VOLUME_NAME_RE.is_match(claim_name) {
        return Err(bad(
            SandboxErrorCodes::INVALID_PVC_NAME,
            format!("PVC claim name '{claim_name}' is not a valid Kubernetes resource name."),
        ));
    }
    Ok(())
}

pub fn ensure_valid_ossfs_volume(ossfs: &Ossfs) -> Result<(), ApiError> {
    if ossfs.bucket.trim().is_empty() {
        return Err(bad(
            SandboxErrorCodes::INVALID_OSSFS_BUCKET,
            "OSSFS bucket cannot be empty.",
        ));
    }
    if ossfs.endpoint.trim().is_empty() {
        return Err(bad(
            SandboxErrorCodes::INVALID_OSSFS_ENDPOINT,
            "OSSFS endpoint cannot be empty.",
        ));
    }
    if let Some(options) = &ossfs.options {
        for opt in options {
            if opt.trim().is_empty() {
                return Err(bad(
                    SandboxErrorCodes::INVALID_OSSFS_OPTION,
                    "OSSFS options must be non-empty strings.",
                ));
            }
            if opt.trim().starts_with('-') {
                return Err(bad(
                    SandboxErrorCodes::INVALID_OSSFS_OPTION,
                    "OSSFS options must be raw option payloads without '-' prefix.",
                ));
            }
        }
    }
    if ossfs.access_key_id.is_none() || ossfs.access_key_secret.is_none() {
        return Err(bad(
            SandboxErrorCodes::INVALID_OSSFS_CREDENTIALS,
            "OSSFS inline credentials are required: accessKeyId and accessKeySecret must be provided.",
        ));
    }
    Ok(())
}

pub fn ensure_egress_configured(
    network_policy: Option<&NetworkPolicy>,
    _egress_config: Option<&EgressConfig>,
) -> Result<(), ApiError> {
    if network_policy.is_none() {
        return Ok(());
    }
    // NOTE(rust-rewrite): the Python version additionally checks `egress.image`,
    // which is not yet modeled on `EgressConfig`. Tracked as a follow-up.
    Ok(())
}

pub fn ensure_credential_proxy_configured(
    credential_proxy: Option<&CredentialProxyConfig>,
    _network_policy: Option<&NetworkPolicy>,
    egress_config: Option<&EgressConfig>,
) -> Result<(), ApiError> {
    let enabled = credential_proxy.map(|c| c.enabled).unwrap_or(false);
    if !enabled {
        return Ok(());
    }
    let mode = egress_config.and_then(|c| c.mode.as_deref());
    if mode != Some("dns+nft") {
        return Err(bad(
            SandboxErrorCodes::INVALID_PARAMETER,
            "credentialProxy.enabled requires server [egress].mode = \"dns+nft\".",
        ));
    }
    Ok(())
}

pub fn ensure_egress_runtime_compatible(
    egress_config: Option<&EgressConfig>,
    runtime: Option<&str>,
) -> Result<(), ApiError> {
    let mode = egress_config.and_then(|c| c.mode.as_deref());
    if mode == Some("dns+nft") && runtime == Some("gvisor") {
        return Err(bad(
            SandboxErrorCodes::INVALID_PARAMETER,
            "egress mode 'dns+nft' is incompatible with the gvisor runtime.",
        ));
    }
    Ok(())
}

/// Validate each volume: exactly one backend, names/paths/backends.
pub fn ensure_volumes_valid(
    volumes: Option<&[Volume]>,
    allowed_host_prefixes: Option<&[String]>,
) -> Result<(), ApiError> {
    let Some(volumes) = volumes else {
        return Ok(());
    };
    let mut seen = std::collections::HashSet::new();
    for volume in volumes {
        if !seen.insert(volume.name.clone()) {
            return Err(bad(
                SandboxErrorCodes::DUPLICATE_VOLUME_NAME,
                format!("Duplicate volume name '{}'.", volume.name),
            ));
        }
        ensure_valid_volume_name(&volume.name)?;
        ensure_valid_mount_path(&volume.mount_path)?;
        ensure_valid_sub_path(volume.sub_path.as_deref())?;

        let backends = [
            volume.host.is_some(),
            volume.pvc.is_some(),
            volume.ossfs.is_some(),
        ];
        let count = backends.iter().filter(|b| **b).count();
        if count != 1 {
            return Err(bad(
                SandboxErrorCodes::INVALID_VOLUME_BACKEND,
                "Exactly one backend (host, pvc, ossfs) must be specified.",
            ));
        }
        if let Some(host) = &volume.host {
            ensure_valid_host_path(&host.path, allowed_host_prefixes)?;
        }
        if let Some(pvc) = &volume.pvc {
            ensure_valid_pvc_name(&pvc.claim_name)?;
        }
        if let Some(ossfs) = &volume.ossfs {
            ensure_valid_ossfs_volume(ossfs)?;
        }
    }
    Ok(())
}

/// Numeric expiry used by the renew endpoint; a convenience wrapper.
pub fn utc_from_timestamp(ts: i64) -> Option<DateTime<Utc>> {
    Utc.timestamp_opt(ts, 0).single()
}
