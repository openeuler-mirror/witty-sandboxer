//! Sandbox-related data models (`models/sandboxes.py`).
//!
//! Field names follow the Python models; `#[serde(rename_all = "camelCase")]`
//! covers the wire aliases declared with pydantic `alias=`.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::exceptions::InvalidArgumentException;

// --------------------------------------------------------------------------
// Image / platform
// --------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SandboxImageAuth {
    pub username: String,
    pub password: String,
}

impl SandboxImageAuth {
    pub fn new(username: impl Into<String>, password: impl Into<String>) -> Self {
        Self {
            username: username.into(),
            password: password.into(),
        }
    }

    pub fn validate(&self) -> Result<(), InvalidArgumentException> {
        if self.username.trim().is_empty() {
            return Err(InvalidArgumentException::new("Username cannot be blank"));
        }
        if self.password.trim().is_empty() {
            return Err(InvalidArgumentException::new("Password cannot be blank"));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SandboxImageSpec {
    pub image: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auth: Option<SandboxImageAuth>,
}

impl SandboxImageSpec {
    pub fn new(image: impl Into<String>) -> Self {
        Self {
            image: image.into(),
            auth: None,
        }
    }

    pub fn with_auth(image: impl Into<String>, auth: SandboxImageAuth) -> Self {
        Self {
            image: image.into(),
            auth: Some(auth),
        }
    }

    pub fn validate(&self) -> Result<(), InvalidArgumentException> {
        if self.image.trim().is_empty() {
            return Err(InvalidArgumentException::new("Image cannot be blank"));
        }
        Ok(())
    }
}

impl From<&str> for SandboxImageSpec {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PlatformOs {
    Linux,
    Windows,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PlatformArch {
    Amd64,
    Arm64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlatformSpec {
    pub os: PlatformOs,
    pub arch: PlatformArch,
}

// --------------------------------------------------------------------------
// Network policy / credential vault
// --------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RuleAction {
    Allow,
    Deny,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkRule {
    pub action: RuleAction,
    pub target: String,
}

impl NetworkRule {
    pub fn new(action: RuleAction, target: impl Into<String>) -> Self {
        Self {
            action,
            target: target.into(),
        }
    }

    pub fn validate(&self) -> Result<(), InvalidArgumentException> {
        if self.target.trim().is_empty() {
            return Err(InvalidArgumentException::new(
                "Network rule target cannot be blank",
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkPolicy {
    #[serde(rename = "defaultAction", default = "default_deny")]
    pub default_action: RuleAction,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub egress: Option<Vec<NetworkRule>>,
}

fn default_deny() -> RuleAction {
    RuleAction::Deny
}

impl Default for NetworkPolicy {
    fn default() -> Self {
        Self {
            default_action: RuleAction::Deny,
            egress: None,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CredentialProxyConfig {
    #[serde(default)]
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LifecycleHook {
    pub command: Vec<String>,
    #[serde(rename = "timeoutSeconds", default, skip_serializing_if = "Option::is_none")]
    pub timeout_seconds: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PeriodicLifecycleHook {
    pub name: String,
    pub schedule: String,
    pub command: Vec<String>,
    #[serde(rename = "timeoutSeconds", default, skip_serializing_if = "Option::is_none")]
    pub timeout_seconds: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SandboxLifecycle {
    #[serde(rename = "preStart", default, skip_serializing_if = "Option::is_none")]
    pub pre_start: Option<LifecycleHook>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub periodic: Option<Vec<PeriodicLifecycleHook>>,
}

impl SandboxLifecycle {
    /// Periodic hook names must be unique.
    pub fn validate(&self) -> Result<(), InvalidArgumentException> {
        if let Some(hooks) = &self.periodic {
            let mut seen = std::collections::HashSet::new();
            for hook in hooks {
                if !seen.insert(hook.name.clone()) {
                    return Err(InvalidArgumentException::new(
                        "Periodic lifecycle hook names must be unique",
                    ));
                }
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InlineCredentialSource {
    pub value: String,
    #[serde(rename = "type", default = "inline_type")]
    pub type_: String,
}

fn inline_type() -> String {
    "inline".into()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Credential {
    pub name: String,
    pub source: InlineCredentialSource,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CredentialMatch {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schemes: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ports: Option<Vec<i32>>,
    pub hosts: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub methods: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paths: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomHeaderEntry {
    pub name: String,
    pub credential: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CredentialSubstitution {
    pub credential: String,
    pub placeholder: String,
    #[serde(rename = "in")]
    pub in_: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CredentialAuth {
    #[serde(rename = "type")]
    pub type_: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credential: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub headers: Option<Vec<CustomHeaderEntry>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub substitutions: Option<Vec<CredentialSubstitution>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CredentialBinding {
    pub name: String,
    #[serde(rename = "match")]
    pub match_: CredentialMatch,
    pub auth: CredentialAuth,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CredentialMetadata {
    pub name: String,
    #[serde(rename = "sourceType")]
    pub source_type: String,
    pub revision: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CredentialAuthMetadata {
    #[serde(rename = "type")]
    pub type_: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CredentialBindingMetadata {
    pub name: String,
    pub revision: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub match_: Option<CredentialMatch>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auth: Option<CredentialAuthMetadata>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CredentialVaultState {
    pub revision: i64,
    pub credentials: Vec<CredentialMetadata>,
    pub bindings: Vec<CredentialBindingMetadata>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CredentialListResponse {
    pub revision: i64,
    pub credentials: Vec<CredentialMetadata>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CredentialBindingListResponse {
    pub revision: i64,
    pub bindings: Vec<CredentialBindingMetadata>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CredentialMutationSet {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub add: Option<Vec<Credential>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replace: Option<Vec<Credential>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delete: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CredentialBindingMutationSet {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub add: Option<Vec<CredentialBinding>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replace: Option<Vec<CredentialBinding>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delete: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CredentialVaultPatchRequest {
    #[serde(rename = "expectedRevision", default, skip_serializing_if = "Option::is_none")]
    pub expected_revision: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credentials: Option<CredentialMutationSet>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bindings: Option<CredentialBindingMutationSet>,
}

// --------------------------------------------------------------------------
// Volumes
// --------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Host {
    pub path: String,
}

impl Host {
    /// Unix absolute paths and Windows drive-letter paths are accepted.
    pub fn validate(&self) -> Result<(), InvalidArgumentException> {
        let ok = self.path.starts_with('/')
            || (self.path.len() >= 3
                && self.path.as_bytes()[1] == b':'
                && matches!(self.path.as_bytes()[2], b'\\' | b'/'));
        if !ok {
            return Err(InvalidArgumentException::new(
                "Host path must be an absolute path starting with '/' or a Windows drive letter",
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pvc {
    #[serde(rename = "claimName")]
    pub claim_name: String,
    #[serde(rename = "createIfNotExists", default = "default_true")]
    pub create_if_not_exists: bool,
    #[serde(rename = "deleteOnSandboxTermination", default)]
    pub delete_on_sandbox_termination: bool,
    #[serde(rename = "storageClass", default, skip_serializing_if = "Option::is_none")]
    pub storage_class: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub storage: Option<String>,
    #[serde(rename = "accessModes", default, skip_serializing_if = "Option::is_none")]
    pub access_modes: Option<Vec<String>>,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ossfs {
    pub bucket: String,
    pub endpoint: String,
    #[serde(default = "default_ossfs_version")]
    pub version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<String>>,
    #[serde(rename = "accessKeyId", default, skip_serializing_if = "Option::is_none")]
    pub access_key_id: Option<String>,
    #[serde(rename = "accessKeySecret", default, skip_serializing_if = "Option::is_none")]
    pub access_key_secret: Option<String>,
}

fn default_ossfs_version() -> String {
    "2.0".into()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Volume {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<Host>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pvc: Option<Pvc>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ossfs: Option<Ossfs>,
    #[serde(rename = "mountPath")]
    pub mount_path: String,
    #[serde(rename = "readOnly", default)]
    pub read_only: bool,
    #[serde(rename = "subPath", default, skip_serializing_if = "Option::is_none")]
    pub sub_path: Option<String>,
}

impl Volume {
    /// Exactly one backend (host, pvc, ossfs) must be specified.
    pub fn validate(&self) -> Result<(), InvalidArgumentException> {
        if self.name.trim().is_empty() {
            return Err(InvalidArgumentException::new("Volume name cannot be blank"));
        }
        if !self.mount_path.starts_with('/') {
            return Err(InvalidArgumentException::new(
                "Mount path must be an absolute path starting with '/'",
            ));
        }
        let count = [self.host.is_some(), self.pvc.is_some(), self.ossfs.is_some()]
            .iter()
            .filter(|v| **v)
            .count();
        if count != 1 {
            return Err(InvalidArgumentException::new(
                "Exactly one backend (host, pvc, ossfs) must be specified",
            ));
        }
        Ok(())
    }
}

// --------------------------------------------------------------------------
// Info / status / pagination
// --------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SandboxStatus {
    pub state: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_transition_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SandboxAllocation {
    pub mode: String,
    pub pool_ref: String,
    pub state: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotStatus {
    pub state: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_transition_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotInfo {
    pub id: String,
    pub sandbox_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub status: SnapshotStatus,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SandboxInfo {
    pub id: String,
    pub status: SandboxStatus,
    #[serde(default)]
    pub entrypoint: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<SandboxImageSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snapshot_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub platform: Option<PlatformSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allocation: Option<SandboxAllocation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extensions: Option<HashMap<String, String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SandboxCreateResponse {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub platform: Option<PlatformSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extensions: Option<HashMap<String, String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateSnapshotRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SandboxRenewResponse {
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SandboxEndpoint {
    pub endpoint: String,
    #[serde(default)]
    pub headers: HashMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
}

impl SandboxEndpoint {
    /// Default headers for execd-plane requests to this endpoint.
    pub fn build_request_headers(
        &self,
        config: &crate::config::ConnectionConfig,
    ) -> HashMap<String, String> {
        let mut headers = HashMap::new();
        headers.insert("User-Agent".to_string(), config.user_agent.clone());
        headers.extend(config.headers.clone());
        headers.extend(self.headers.clone());
        if config.use_server_proxy {
            let api_key = config.get_api_key();
            if !api_key.is_empty() {
                headers.insert("OPEN-SANDBOX-API-KEY".to_string(), api_key);
            }
        }
        headers
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaginationInfo {
    pub page: i64,
    pub page_size: i64,
    pub total_items: i64,
    pub total_pages: i64,
    pub has_next_page: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PagedSandboxInfos {
    pub sandbox_infos: Vec<SandboxInfo>,
    pub pagination: PaginationInfo,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PagedSnapshotInfos {
    pub snapshot_infos: Vec<SnapshotInfo>,
    pub pagination: PaginationInfo,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SandboxFilter {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub states: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotFilter {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sandbox_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub states: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SandboxMetrics {
    pub cpu_count: f64,
    pub cpu_used_percentage: f64,
    pub memory_total_in_mib: f64,
    pub memory_used_in_mib: f64,
    pub timestamp: i64,
}

/// Sandbox lifecycle state constants (`SandboxState`).
pub struct SandboxState;

impl SandboxState {
    pub const PENDING: &'static str = "Pending";
    pub const RUNNING: &'static str = "Running";
    pub const PAUSING: &'static str = "Pausing";
    pub const PAUSED: &'static str = "Paused";
    pub const STOPPING: &'static str = "Stopping";
    pub const TERMINATED: &'static str = "Terminated";
    pub const FAILED: &'static str = "Failed";
    pub const UNKNOWN: &'static str = "Unknown";

    pub fn values() -> Vec<&'static str> {
        vec![
            Self::PENDING,
            Self::RUNNING,
            Self::PAUSING,
            Self::PAUSED,
            Self::STOPPING,
            Self::TERMINATED,
            Self::FAILED,
            Self::UNKNOWN,
        ]
    }
}

/// Sandbox origin constants (`SandboxOrigin`).
pub struct SandboxOrigin;

impl SandboxOrigin {
    pub const TEMPLATE: &'static str = "template";
    pub const UNKNOWN: &'static str = "unknown";

    pub fn values() -> Vec<&'static str> {
        vec![Self::TEMPLATE, Self::UNKNOWN]
    }
}
