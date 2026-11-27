//! Port of `opensandbox/services/sandbox.py` (`Sandboxes` Protocol).

use std::collections::HashMap;
use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};

use crate::exceptions::Result;
use crate::models::sandboxes::{
    CreateSnapshotRequest, CredentialProxyConfig, NetworkPolicy, PagedSandboxInfos,
    PagedSnapshotInfos, PlatformSpec, SandboxCreateResponse, SandboxEndpoint, SandboxFilter,
    SandboxImageSpec, SandboxInfo, SandboxLifecycle, SandboxRenewResponse, SnapshotFilter,
    SnapshotInfo, Volume,
};
use crate::models::templates::{
    CreateTemplateRequest, PagedTemplateInfos, TemplateFilter, TemplateInfo,
};

/// Keyword-argument bundle for [`Sandboxes::create_sandbox`].
///
/// Python uses keyword arguments; Rust models them with an explicit params
/// struct so that defaults and optional fields stay readable.
#[derive(Debug, Clone)]
pub struct CreateSandboxParams {
    pub spec: Option<SandboxImageSpec>,
    pub entrypoint: Option<Vec<String>>,
    pub env: HashMap<String, String>,
    pub metadata: HashMap<String, String>,
    /// `None` creates a sandbox that requires explicit cleanup.
    pub timeout: Option<Duration>,
    pub resource: HashMap<String, String>,
    pub network_policy: Option<NetworkPolicy>,
    pub extensions: HashMap<String, String>,
    pub volumes: Option<Vec<Volume>>,
    pub platform: Option<PlatformSpec>,
    pub secure_access: bool,
    pub snapshot_id: Option<String>,
    pub credential_proxy: Option<CredentialProxyConfig>,
    pub resource_requests: Option<HashMap<String, String>>,
    pub lifecycle: Option<SandboxLifecycle>,
}

impl Default for CreateSandboxParams {
    fn default() -> Self {
        Self {
            spec: None,
            entrypoint: None,
            env: HashMap::new(),
            metadata: HashMap::new(),
            timeout: None,
            resource: HashMap::new(),
            network_policy: None,
            extensions: HashMap::new(),
            volumes: None,
            platform: None,
            secure_access: false,
            snapshot_id: None,
            credential_proxy: None,
            resource_requests: None,
            lifecycle: None,
        }
    }
}

/// Core sandbox lifecycle management service.
#[async_trait]
pub trait Sandboxes: Send + Sync {
    async fn create_sandbox(&self, params: CreateSandboxParams) -> Result<SandboxCreateResponse>;

    async fn create_sandbox_from_template(
        &self,
        template_id: &str,
        timeout: Duration,
        metadata: Option<HashMap<String, String>>,
        network_policy: Option<NetworkPolicy>,
        extensions: Option<HashMap<String, String>>,
    ) -> Result<SandboxCreateResponse>;

    async fn get_sandbox_info(&self, sandbox_id: &str) -> Result<SandboxInfo>;

    async fn list_sandboxes(&self, filter: SandboxFilter) -> Result<PagedSandboxInfos>;

    /// `None` values in `patch` delete keys (JSON Merge Patch semantics).
    async fn patch_sandbox_metadata(
        &self,
        sandbox_id: &str,
        patch: HashMap<String, Option<String>>,
    ) -> Result<SandboxInfo>;

    async fn get_sandbox_endpoint(
        &self,
        sandbox_id: &str,
        port: u16,
        use_server_proxy: bool,
    ) -> Result<SandboxEndpoint>;

    async fn get_signed_sandbox_endpoint(
        &self,
        sandbox_id: &str,
        port: u16,
        expires: i64,
        use_server_proxy: bool,
    ) -> Result<SandboxEndpoint>;

    async fn pause_sandbox(&self, sandbox_id: &str) -> Result<()>;

    async fn resume_sandbox(&self, sandbox_id: &str) -> Result<()>;

    async fn renew_sandbox_expiration(
        &self,
        sandbox_id: &str,
        new_expiration_time: DateTime<Utc>,
    ) -> Result<SandboxRenewResponse>;

    async fn kill_sandbox(&self, sandbox_id: &str) -> Result<()>;

    async fn create_snapshot(
        &self,
        sandbox_id: &str,
        request: Option<CreateSnapshotRequest>,
    ) -> Result<SnapshotInfo>;

    async fn get_snapshot(&self, snapshot_id: &str) -> Result<SnapshotInfo>;

    async fn list_snapshots(&self, filter: SnapshotFilter) -> Result<PagedSnapshotInfos>;

    async fn delete_snapshot(&self, snapshot_id: &str) -> Result<()>;

    async fn create_template(&self, request: CreateTemplateRequest) -> Result<TemplateInfo>;

    async fn get_template(&self, template_id: &str) -> Result<TemplateInfo>;

    async fn list_templates(&self, filter: TemplateFilter) -> Result<PagedTemplateInfos>;

    async fn delete_template(&self, template_id: &str) -> Result<()>;

    /// Remove all cached endpoints for a sandbox. No-op if caching is disabled.
    fn invalidate_endpoint_cache(&self, sandbox_id: &str);
}
