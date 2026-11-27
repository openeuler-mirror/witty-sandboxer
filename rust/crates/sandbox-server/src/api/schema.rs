//! Pydantic-equivalent request/response schemas for the Lifecycle API
//! (`api/schema.py`). Serde handles camelCase wire names and optional fields.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::constants::OPENSANDBOX_LIFECYCLE;

// ============================================================================
// Image Specification
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageAuth {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageSpec {
    pub uri: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auth: Option<ImageAuth>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlatformSpec {
    pub os: String,
    pub arch: String,
}

/// Runtime resource constraints (`ResourceLimits`, a `Dict[str, str]` root).
pub type ResourceLimits = BTreeMap<String, String>;

// ============================================================================
// Network
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkRule {
    pub action: String,
    pub target: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkPolicy {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_action: Option<String>,
    #[serde(default)]
    pub egress: Vec<NetworkRule>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CredentialProxyConfig {
    #[serde(default)]
    pub enabled: bool,
}

// ============================================================================
// Lifecycle hooks
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LifecycleHook {
    pub command: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_seconds: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PeriodicLifecycleHook {
    pub name: String,
    pub schedule: String,
    pub command: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_seconds: Option<i64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SandboxLifecycle {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pre_start: Option<LifecycleHook>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub periodic: Option<Vec<PeriodicLifecycleHook>>,
}

impl SandboxLifecycle {
    /// `validate_periodic_names`: periodic hook names must be unique.
    pub fn validate(&self) -> Result<(), String> {
        if let Some(hooks) = &self.periodic {
            let mut seen = std::collections::HashSet::new();
            for hook in hooks {
                if !seen.insert(hook.name.as_str()) {
                    return Err("Periodic lifecycle hook names must be unique.".into());
                }
            }
        }
        Ok(())
    }
}

// ============================================================================
// Volumes
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Host {
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Pvc {
    pub claim_name: String,
    #[serde(default = "default_true")]
    pub create_if_not_exists: bool,
    #[serde(default)]
    pub delete_on_sandbox_termination: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub storage_class: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub storage: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub access_modes: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Ossfs {
    pub bucket: String,
    pub endpoint: String,
    #[serde(default = "default_ossfs_version")]
    pub version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub access_key_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub access_key_secret: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Volume {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<Host>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pvc: Option<Pvc>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ossfs: Option<Ossfs>,
    pub mount_path: String,
    #[serde(default)]
    pub read_only: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sub_path: Option<String>,
}

fn default_true() -> bool {
    true
}
fn default_ossfs_version() -> String {
    "2.0".into()
}

// ============================================================================
// Sandbox
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SandboxStatus {
    pub state: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_transition_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateSandboxRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<ImageSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snapshot_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub platform: Option<PlatformSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resource_limits: Option<ResourceLimits>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resource_requests: Option<ResourceLimits>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub env: Option<BTreeMap<String, Option<String>>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lifecycle: Option<SandboxLifecycle>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entrypoint: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub network_policy: Option<NetworkPolicy>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credential_proxy: Option<CredentialProxyConfig>,
    #[serde(default)]
    pub secure_access: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volumes: Option<Vec<Volume>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extensions: Option<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template_id: Option<String>,
}

impl CreateSandboxRequest {
    /// Port of `validate_source_and_entrypoint`. Returns a message on failure.
    pub fn validate(&self) -> Result<(), String> {
        if let Some(env) = &self.env {
            if env.contains_key(OPENSANDBOX_LIFECYCLE) {
                return Err(format!(
                    "Environment variable '{OPENSANDBOX_LIFECYCLE}' is reserved. \
                     Use the lifecycle request field instead."
                ));
            }
        }

        let template_id = self.template_id.as_deref().unwrap_or("").trim();
        if !template_id.is_empty() {
            let mut present = Vec::new();
            if self.image.is_some() {
                present.push("image");
            }
            if self.snapshot_id.as_deref().unwrap_or("").trim().is_empty() == false {
                present.push("snapshotId");
            }
            if self.entrypoint.is_some() {
                present.push("entrypoint");
            }
            if self.env.is_some() {
                present.push("env");
            }
            if self.resource_limits.is_some() {
                present.push("resourceLimits");
            }
            if self.resource_requests.is_some() {
                present.push("resourceRequests");
            }
            if self.volumes.is_some() {
                present.push("volumes");
            }
            if self.platform.is_some() {
                present.push("platform");
            }
            if self.credential_proxy.is_some() {
                present.push("credentialProxy");
            }
            if self.secure_access {
                present.push("secureAccess");
            }
            if self.lifecycle.is_some() {
                present.push("lifecycle");
            }
            if !present.is_empty() {
                present.sort();
                return Err(format!(
                    "templateId cannot be combined with: {}; the workload shape is fixed by \
                     the template's golden image.",
                    present.join(", ")
                ));
            }
            if self.timeout.is_none() {
                return Err("timeout is required when templateId is provided.".into());
            }
            return Ok(());
        }

        let has_pool_ref = self
            .extensions
            .as_ref()
            .and_then(|e| e.get("poolRef"))
            .map(|v| !v.trim().is_empty())
            .unwrap_or(false);
        if has_pool_ref {
            if self.lifecycle.is_some() {
                return Err("lifecycle cannot be used together with poolRef.".into());
            }
            if !self.snapshot_id.as_deref().unwrap_or("").trim().is_empty() {
                return Err("snapshotId cannot be used together with poolRef.".into());
            }
            return Ok(());
        }

        if self
            .credential_proxy
            .as_ref()
            .map(|c| c.enabled)
            .unwrap_or(false)
            && self.network_policy.is_none()
        {
            return Err("credentialProxy.enabled requires networkPolicy.".into());
        }

        let has_image = self
            .image
            .as_ref()
            .map(|i| !i.uri.trim().is_empty())
            .unwrap_or(false);
        let has_snapshot = !self.snapshot_id.as_deref().unwrap_or("").trim().is_empty();
        if has_image == has_snapshot {
            return Err("Exactly one of image or snapshotId must be provided.".into());
        }
        if has_image
            && self
                .entrypoint
                .as_ref()
                .map(|e| e.is_empty())
                .unwrap_or(true)
        {
            return Err("Entrypoint is required when image is provided.".into());
        }
        if self.resource_limits.is_none() {
            return Err("resourceLimits is required when poolRef is not provided.".into());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateSandboxResponse {
    pub id: String,
    pub status: SandboxStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extensions: Option<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub platform: Option<PlatformSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entrypoint: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AllocationSummary {
    pub mode: String,
    pub pool_ref: String,
    pub state: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sandbox {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<ImageSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snapshot_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub platform: Option<PlatformSpec>,
    pub status: SandboxStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extensions: Option<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allocation: Option<AllocationSummary>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entrypoint: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

/// Metadata merge-patch body: non-null adds/replaces, null deletes.
pub type PatchSandboxMetadataRequest = BTreeMap<String, Option<String>>;

// ============================================================================
// Snapshots
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotStatus {
    pub state: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_transition_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CreateSnapshotRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub id: String,
    pub sandbox_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub status: SnapshotStatus,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotFilter {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sandbox_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ListSnapshotsRequest {
    #[serde(default)]
    pub filter: SnapshotFilter,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pagination: Option<PaginationRequest>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListSnapshotsResponse {
    pub items: Vec<Snapshot>,
    pub pagination: PaginationInfo,
}

// ============================================================================
// List sandboxes
// ============================================================================

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SandboxFilter {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaginationRequest {
    #[serde(default = "default_page")]
    pub page: u32,
    #[serde(default = "default_page_size")]
    pub page_size: u32,
}

fn default_page() -> u32 {
    1
}
fn default_page_size() -> u32 {
    20
}

impl Default for PaginationRequest {
    fn default() -> Self {
        Self {
            page: 1,
            page_size: 20,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ListSandboxesRequest {
    #[serde(default)]
    pub filter: SandboxFilter,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pagination: Option<PaginationRequest>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaginationInfo {
    pub page: u32,
    pub page_size: u32,
    pub total_items: u64,
    pub total_pages: u64,
    pub has_next_page: bool,
}

impl PaginationInfo {
    pub fn new(page: u32, page_size: u32, total_items: u64) -> Self {
        let total_pages = if page_size == 0 {
            0
        } else {
            (total_items + page_size as u64 - 1) / page_size as u64
        };
        Self {
            page,
            page_size,
            total_items,
            total_pages,
            has_next_page: (page as u64) < total_pages,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListSandboxesResponse {
    pub items: Vec<Sandbox>,
    pub pagination: PaginationInfo,
}

// ============================================================================
// Renew expiration / Endpoint / Error
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenewSandboxExpirationRequest {
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenewSandboxExpirationResponse {
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Endpoint {
    pub endpoint: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub headers: Option<BTreeMap<String, String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorResponse {
    pub code: String,
    pub message: String,
}

// ============================================================================
// Pools
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PoolCapacitySpec {
    pub buffer_max: i64,
    pub buffer_min: i64,
    pub pool_max: i64,
    pub pool_min: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatePoolRequest {
    pub name: String,
    pub template: serde_json::Value,
    pub capacity_spec: PoolCapacitySpec,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePoolRequest {
    pub capacity_spec: PoolCapacitySpec,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoolStatus {
    pub total: i64,
    pub allocated: i64,
    pub available: i64,
    pub revision: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PoolResponse {
    pub name: String,
    pub capacity_spec: PoolCapacitySpec,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<PoolStatus>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListPoolsResponse {
    pub items: Vec<PoolResponse>,
}

// ============================================================================
// Fsb templates
// ============================================================================

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FsbTemplateReadiness {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub probe: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warmup_seconds: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateFsbTemplateRequest {
    pub image: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resource_limits: Option<ResourceLimits>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entrypoint: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub readiness: Option<FsbTemplateReadiness>,
    pub publish: String,
    #[serde(default = "default_format")]
    pub format: String,
}

fn default_format() -> String {
    "overlaybd".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FsbTemplateStatus {
    pub phase: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manifest_ref: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FsbTemplate {
    pub template_id: String,
    pub image: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resource_limits: Option<ResourceLimits>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entrypoint: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub readiness: Option<FsbTemplateReadiness>,
    pub publish: String,
    pub format: String,
    pub status: FsbTemplateStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListFsbTemplatesResponse {
    pub items: Vec<FsbTemplate>,
    pub pagination: PaginationInfo,
}

// ============================================================================
// Metrics
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MetricsEvent {
    pub event_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sandbox_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    pub create_duration_ms: i64,
    pub success: bool,
}
