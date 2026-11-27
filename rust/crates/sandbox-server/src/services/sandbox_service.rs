//! Sandbox service layer trait and helpers (`services/sandbox_service.py`).
//!
//! The Python `SandboxService` ABC is expressed here as an `async_trait` to
//! allow both Docker and Kubernetes providers to implement it.

use std::collections::BTreeMap;
use std::net::{SocketAddr, UdpSocket};

use async_trait::async_trait;

use crate::api::error::ApiError;
use crate::api::schema::{
    CreateSandboxRequest, CreateSandboxResponse, Endpoint, ListSandboxesRequest,
    ListSandboxesResponse, PatchSandboxMetadataRequest, RenewSandboxExpirationRequest,
    RenewSandboxExpirationResponse, Sandbox,
};
use crate::services::constants::RESERVED_LABEL_PREFIX;
use crate::services::diagnostics::DiagnosticResult;
use crate::services::validators::ensure_valid_port;

/// Abstract service interface for sandbox lifecycle operations.
#[async_trait]
pub trait SandboxService: Send + Sync {
    /// Inject a tenant provider (no-op for non-K8s implementations).
    fn set_tenant_provider(&self, _provider: std::sync::Arc<dyn crate::tenants::provider::TenantProvider>) {}

    /// Release service-owned background readers and connections.
    fn close(&self) {}

    async fn create_sandbox(
        &self,
        request: CreateSandboxRequest,
    ) -> Result<CreateSandboxResponse, ApiError>;

    fn list_sandboxes(&self, request: ListSandboxesRequest) -> Result<ListSandboxesResponse, ApiError>;

    fn get_sandbox(&self, sandbox_id: &str) -> Result<Sandbox, ApiError>;

    fn delete_sandbox(&self, sandbox_id: &str) -> Result<(), ApiError>;

    fn pause_sandbox(&self, sandbox_id: &str) -> Result<(), ApiError>;

    fn resume_sandbox(&self, sandbox_id: &str) -> Result<(), ApiError>;

    fn renew_expiration(
        &self,
        sandbox_id: &str,
        request: RenewSandboxExpirationRequest,
    ) -> Result<RenewSandboxExpirationResponse, ApiError>;

    fn patch_sandbox_metadata(
        &self,
        sandbox_id: &str,
        patch: PatchSandboxMetadataRequest,
    ) -> Result<Sandbox, ApiError>;

    // Diagnostics (DevOps)
    fn get_sandbox_log_diagnostics(
        &self,
        sandbox_id: &str,
        scope: &str,
    ) -> Result<DiagnosticResult, ApiError>;

    fn get_sandbox_event_diagnostics(
        &self,
        sandbox_id: &str,
        scope: &str,
    ) -> Result<DiagnosticResult, ApiError>;

    fn get_sandbox_logs(
        &self,
        sandbox_id: &str,
        tail: usize,
        since: Option<&str>,
        container: Option<&str>,
    ) -> Result<String, ApiError>;

    fn get_sandbox_inspect(&self, sandbox_id: &str) -> Result<String, ApiError>;

    fn get_sandbox_events(&self, sandbox_id: &str, limit: usize) -> Result<String, ApiError>;

    fn get_endpoint(
        &self,
        sandbox_id: &str,
        port: u16,
        resolve_internal: bool,
        expires: Option<i64>,
        use_proxy_host: bool,
    ) -> Result<Endpoint, ApiError>;
}

/// Shared helper functions from the Python base class.
pub struct SandboxServiceHelpers;

impl SandboxServiceHelpers {
    /// Generate a unique sandbox identifier (RFC4122 UUID4 with hyphens).
    pub fn generate_sandbox_id() -> String {
        uuid::Uuid::new_v4().to_string()
    }

    /// Resolve the outward-facing IPv4 address for hosts binding to 0.0.0.0.
    ///
    /// Best-effort UDP-connect trick mirroring the Python `socket.connect`
    /// implementation, with loopback fallback.
    pub fn resolve_bind_ip() -> String {
        if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
            if sock.connect(SocketAddr::from(([8, 8, 8, 8], 80))).is_ok() {
                if let Ok(addr) = sock.local_addr() {
                    let ip = addr.ip().to_string();
                    if !ip.is_empty() {
                        return ip;
                    }
                }
            }
        }
        "127.0.0.1".to_string()
    }

    /// Validate that the supplied port falls within the allowed range.
    pub fn validate_port(port: u16) -> Result<(), ApiError> {
        ensure_valid_port(port)
    }

    /// True for keys under the reserved `opensandbox.io/` prefix.
    pub fn is_system_label(key: &str) -> bool {
        key.starts_with(RESERVED_LABEL_PREFIX)
    }

    /// Apply a JSON Merge Patch to labels: separate user metadata, merge,
    /// validate, rebuild (`_apply_metadata_patch`).
    pub fn apply_metadata_patch(
        labels: &BTreeMap<String, String>,
        patch: &PatchSandboxMetadataRequest,
    ) -> Result<BTreeMap<String, String>, ApiError> {
        for key in patch.keys() {
            if Self::is_system_label(key) {
                return Err(ApiError::bad_request_with_code(
                    "INVALID_METADATA_LABEL",
                    format!("Metadata key '{key}' is reserved (opensandbox.io/ prefix)."),
                ));
            }
        }

        let additions: BTreeMap<String, String> = patch
            .iter()
            .filter_map(|(k, v)| v.as_ref().map(|v| (k.clone(), v.clone())))
            .collect();
        if !additions.is_empty() {
            crate::services::validators::ensure_metadata_labels(Some(&additions))?;
        }

        let mut current: BTreeMap<String, String> = labels
            .iter()
            .filter(|(k, _)| !Self::is_system_label(k))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();

        for (key, value) in patch {
            match value {
                None => {
                    current.remove(key);
                }
                Some(v) => {
                    current.insert(key.clone(), v.clone());
                }
            }
        }

        let mut new_labels: BTreeMap<String, String> = labels
            .iter()
            .filter(|(k, _)| Self::is_system_label(k))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        new_labels.extend(current);
        Ok(new_labels)
    }
}
