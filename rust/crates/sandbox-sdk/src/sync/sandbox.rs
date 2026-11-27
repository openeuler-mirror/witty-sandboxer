//! Port of `opensandbox/sync/sandbox.py` (`SandboxSync`).
//!
//! Blocking facade mirroring [`crate::sandbox::Sandbox`]. Each method drives
//! the corresponding async call on the shared sync runtime.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Utc};

use crate::config::ConnectionConfig;
use crate::exceptions::Result;
use crate::models::diagnostics::DiagnosticContent;
use crate::models::sandboxes::{
    NetworkPolicy, NetworkRule, SandboxEndpoint, SandboxInfo, SandboxMetrics, SandboxRenewResponse,
    SnapshotInfo,
};
use crate::sandbox::{Sandbox, SandboxCreateOptions};
use crate::services::command::Commands;
use crate::services::diagnostics::Diagnostics;
use crate::services::egress::Egress;
use crate::services::filesystem::Filesystem;
use crate::services::isolated::IsolationService;
use crate::services::metrics::Metrics;
use crate::sync::block_on;

/// Blocking sandbox handle (`SandboxSync`).
pub struct SandboxSync {
    inner: Sandbox,
}

impl SandboxSync {
    pub fn from_async(inner: Sandbox) -> Self {
        Self { inner }
    }

    pub fn into_async(self) -> Sandbox {
        self.inner
    }

    pub fn as_async(&self) -> &Sandbox {
        &self.inner
    }

    pub fn sandbox_id(&self) -> &str {
        &self.inner.sandbox_id
    }

    pub fn origin(&self) -> &str {
        self.inner.origin()
    }

    pub fn is_template_origin(&self) -> bool {
        self.inner.is_template_origin()
    }

    pub fn connection_config(&self) -> &ConnectionConfig {
        self.inner.connection_config()
    }

    // ------------------------------------------------------------------
    // Constructors
    // ------------------------------------------------------------------

    /// Create a sandbox and return a ready-to-use blocking handle.
    pub fn create(options: SandboxCreateOptions) -> Result<Self> {
        block_on(Sandbox::create(options)).map(Self::from_async)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn create_from_template(
        template_id: &str,
        timeout: Duration,
        ready_timeout: Duration,
        metadata: Option<HashMap<String, String>>,
        network_policy: Option<NetworkPolicy>,
        extensions: Option<HashMap<String, String>>,
        connection_config: Option<ConnectionConfig>,
        health_check_polling_interval: Duration,
        skip_health_check: bool,
    ) -> Result<Self> {
        block_on(Sandbox::create_from_template(
            template_id,
            timeout,
            ready_timeout,
            metadata,
            network_policy,
            extensions,
            connection_config,
            health_check_polling_interval,
            skip_health_check,
        ))
        .map(Self::from_async)
    }

    pub fn connect(
        sandbox_id: &str,
        connection_config: Option<ConnectionConfig>,
        ready_timeout: Duration,
        health_check_polling_interval: Duration,
        skip_health_check: bool,
    ) -> Result<Self> {
        block_on(Sandbox::connect(
            sandbox_id,
            connection_config,
            ready_timeout,
            health_check_polling_interval,
            skip_health_check,
        ))
        .map(Self::from_async)
    }

    pub fn resume(
        sandbox_id: &str,
        connection_config: Option<ConnectionConfig>,
        ready_timeout: Duration,
        health_check_polling_interval: Duration,
        skip_health_check: bool,
    ) -> Result<Self> {
        block_on(Sandbox::resume(
            sandbox_id,
            connection_config,
            ready_timeout,
            health_check_polling_interval,
            skip_health_check,
        ))
        .map(Self::from_async)
    }

    // ------------------------------------------------------------------
    // Service accessors
    // ------------------------------------------------------------------

    pub fn files(&self) -> Result<Arc<dyn Filesystem>> {
        block_on(self.inner.files())
    }

    pub fn commands(&self) -> Result<Arc<dyn Commands>> {
        block_on(self.inner.commands())
    }

    pub fn metrics(&self) -> Result<Arc<dyn Metrics>> {
        block_on(self.inner.metrics())
    }

    pub fn isolation(&self) -> Result<Arc<dyn IsolationService>> {
        block_on(self.inner.isolation())
    }

    pub fn diagnostics(&self) -> Arc<dyn Diagnostics> {
        self.inner.diagnostics()
    }

    pub fn egress(&self) -> Result<Arc<dyn Egress>> {
        block_on(self.inner.egress())
    }

    pub fn credential_vault(&self) -> Result<Arc<dyn Egress>> {
        block_on(self.inner.credential_vault())
    }

    // ------------------------------------------------------------------
    // Info / endpoint / lifecycle
    // ------------------------------------------------------------------

    pub fn get_info(&self) -> Result<SandboxInfo> {
        block_on(self.inner.get_info())
    }

    pub fn get_endpoint(&self, port: u16) -> Result<SandboxEndpoint> {
        block_on(self.inner.get_endpoint(port))
    }

    pub fn get_signed_endpoint(&self, port: u16, expires: i64) -> Result<SandboxEndpoint> {
        block_on(self.inner.get_signed_endpoint(port, expires))
    }

    pub fn get_metrics(&self) -> Result<SandboxMetrics> {
        block_on(self.inner.get_metrics())
    }

    pub fn get_diagnostic_logs(&self, scope: &str) -> Result<DiagnosticContent> {
        block_on(self.inner.get_diagnostic_logs(scope))
    }

    pub fn get_diagnostic_events(&self, scope: &str) -> Result<DiagnosticContent> {
        block_on(self.inner.get_diagnostic_events(scope))
    }

    pub fn renew(&self, timeout: Duration) -> Result<SandboxRenewResponse> {
        block_on(self.inner.renew(timeout))
    }

    pub fn renew_until(&self, expires_at: DateTime<Utc>) -> Result<SandboxRenewResponse> {
        block_on(self.inner.renew_until(expires_at))
    }

    pub fn patch_metadata(
        &self,
