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
