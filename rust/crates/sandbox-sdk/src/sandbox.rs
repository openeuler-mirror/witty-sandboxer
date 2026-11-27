//! Port of `opensandbox/sandbox.py` (`Sandbox` facade).

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Utc};

use crate::adapters::factory::AdapterFactory;
use crate::config::ConnectionConfig;
use crate::constants::{DEFAULT_EGRESS_PORT, DEFAULT_EXECD_PORT};
use crate::exceptions::{
    InvalidArgumentException, Result, SandboxException, SandboxReadyTimeoutException,
};
use crate::internal::lifecycle_metrics::report_sandbox_create_metric;
use crate::internal::readiness::{validate_polling_interval, ReadinessBudget};
use crate::models::diagnostics::DiagnosticContent;
use crate::models::sandboxes::{
    CredentialProxyConfig, NetworkPolicy, NetworkRule, PlatformSpec, SandboxCreateResponse,
    SandboxEndpoint, SandboxImageSpec, SandboxInfo, SandboxLifecycle, SandboxMetrics,
    SandboxOrigin, SandboxRenewResponse, SnapshotInfo, Volume,
};
use crate::services::command::Commands;
use crate::services::diagnostics::Diagnostics;
use crate::services::egress::Egress;
use crate::services::filesystem::Filesystem;
use crate::services::health::Health;
use crate::services::isolated::IsolationService;
use crate::services::metrics::Metrics;
use crate::services::sandbox::{CreateSandboxParams, Sandboxes};

/// Default entrypoint used when the caller does not provide one.
pub const DEFAULT_ENTRYPOINT: &[&str] = &["tail", "-f", "/dev/null"];

/// Keyword-argument bundle for [`Sandbox::create`].
#[derive(Debug, Clone)]
pub struct SandboxCreateOptions {
    pub image: Option<SandboxImageSpec>,
    pub snapshot_id: Option<String>,
    /// `None` requires explicit cleanup.
    pub timeout: Option<Duration>,
    pub ready_timeout: Duration,
    pub env: Option<HashMap<String, String>>,
    pub metadata: Option<HashMap<String, String>>,
    pub resource: Option<HashMap<String, String>>,
    pub resource_requests: Option<HashMap<String, String>>,
    pub platform: Option<PlatformSpec>,
    pub network_policy: Option<NetworkPolicy>,
    pub credential_proxy: Option<CredentialProxyConfig>,
    pub extensions: Option<HashMap<String, String>>,
    pub secure_access: bool,
    pub entrypoint: Option<Vec<String>>,
    pub volumes: Option<Vec<Volume>>,
    pub connection_config: Option<ConnectionConfig>,
    pub health_check_polling_interval: Duration,
    pub skip_health_check: bool,
    pub lifecycle: Option<SandboxLifecycle>,
}

impl Default for SandboxCreateOptions {
    fn default() -> Self {
        Self {
            image: None,
