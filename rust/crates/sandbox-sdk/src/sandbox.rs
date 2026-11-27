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
            snapshot_id: None,
            timeout: Some(Duration::from_secs(600)),
            ready_timeout: Duration::from_secs(30),
            env: None,
            metadata: None,
            resource: None,
            resource_requests: None,
            platform: None,
            network_policy: None,
            credential_proxy: None,
            extensions: None,
            secure_access: false,
            entrypoint: None,
            volumes: None,
            connection_config: None,
            health_check_polling_interval: Duration::from_millis(200),
            skip_health_check: false,
            lifecycle: None,
        }
    }
}

/// Fully configured, ready-to-use sandbox handle.
pub struct Sandbox {
    pub sandbox_id: String,
    config: ConnectionConfig,
    origin: String,
    factory: AdapterFactory,
    sandboxes: Arc<dyn Sandboxes>,
}

impl std::fmt::Debug for Sandbox {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Sandbox")
            .field("sandbox_id", &self.sandbox_id)
            .field("origin", &self.origin)
            .finish()
    }
}

impl Sandbox {
    fn new(
        sandbox_id: String,
        config: ConnectionConfig,
        origin: String,
        factory: AdapterFactory,
        sandboxes: Arc<dyn Sandboxes>,
    ) -> Self {
        Self {
            sandbox_id,
            config,
            origin,
            factory,
            sandboxes,
        }
    }

    pub fn origin(&self) -> &str {
        &self.origin
    }

    pub fn connection_config(&self) -> &ConnectionConfig {
        &self.config
    }

    /// `true` when the sandbox was created from an fsb template.
    pub fn is_template_origin(&self) -> bool {
        self.origin == SandboxOrigin::TEMPLATE
    }

    // ------------------------------------------------------------------
    // Service accessors
    // ------------------------------------------------------------------
    //
    // Python caches services after endpoint resolution. The Rust facade
    // resolves endpoints on demand; `SandboxesAdapter`'s endpoint cache keeps
    // the request count identical.

    async fn endpoint(&self, port: u16) -> Result<SandboxEndpoint> {
        self.sandboxes
            .get_sandbox_endpoint(&self.sandbox_id, port, self.config.use_server_proxy)
            .await
    }

    pub async fn files(&self) -> Result<Arc<dyn Filesystem>> {
        Ok(self
            .factory
            .create_filesystem_service(self.endpoint(DEFAULT_EXECD_PORT).await?))
    }

    pub async fn commands(&self) -> Result<Arc<dyn Commands>> {
        Ok(self
            .factory
            .create_command_service(self.endpoint(DEFAULT_EXECD_PORT).await?))
    }

    pub async fn metrics(&self) -> Result<Arc<dyn Metrics>> {
        Ok(self
            .factory
            .create_metrics_service(self.endpoint(DEFAULT_EXECD_PORT).await?))
    }

    pub async fn isolation(&self) -> Result<Arc<dyn IsolationService>> {
        Ok(self
            .factory
            .create_isolated_session_service(self.endpoint(DEFAULT_EXECD_PORT).await?))
    }

    pub fn diagnostics(&self) -> Arc<dyn Diagnostics> {
        self.factory.create_diagnostics_service()
    }

    /// Egress policy service. Template-origin sandboxes use the lifecycle
    /// control plane; otherwise the sandbox-side egress sidecar is used.
    pub async fn egress(&self) -> Result<Arc<dyn Egress>> {
        if self.is_template_origin() {
            return Ok(self
                .factory
                .create_network_policy_service(self.sandbox_id.clone()));
        }
        Ok(self
            .factory
            .create_egress_service(self.endpoint(DEFAULT_EGRESS_PORT).await?))
    }

    pub async fn credential_vault(&self) -> Result<Arc<dyn Egress>> {
        self.egress().await
    }

    // ------------------------------------------------------------------
    // Info / endpoint / lifecycle
    // ------------------------------------------------------------------

    pub async fn get_info(&self) -> Result<SandboxInfo> {
        self.sandboxes.get_sandbox_info(&self.sandbox_id).await
    }

    pub async fn get_endpoint(&self, port: u16) -> Result<SandboxEndpoint> {
        self.sandboxes
            .get_sandbox_endpoint(&self.sandbox_id, port, self.config.use_server_proxy)
            .await
    }

    pub async fn get_signed_endpoint(&self, port: u16, expires: i64) -> Result<SandboxEndpoint> {
        self.sandboxes
            .get_signed_sandbox_endpoint(&self.sandbox_id, port, expires, self.config.use_server_proxy)
            .await
    }

    pub async fn get_metrics(&self) -> Result<SandboxMetrics> {
        self.metrics().await?.get_metrics(&self.sandbox_id).await
    }

    pub async fn get_diagnostic_logs(&self, scope: &str) -> Result<DiagnosticContent> {
        self.diagnostics()
            .get_logs(&format!("{}:{scope}", self.sandbox_id))
            .await
    }

    pub async fn get_diagnostic_events(&self, scope: &str) -> Result<DiagnosticContent> {
        self.diagnostics()
            .get_events(&format!("{}:{scope}", self.sandbox_id))
            .await
    }

    pub async fn renew(&self, timeout: Duration) -> Result<SandboxRenewResponse> {
        let expires_at = Utc::now()
            + chrono::Duration::from_std(timeout).unwrap_or_else(|_| chrono::Duration::zero());
        self.renew_until(expires_at).await
    }

    pub async fn renew_until(&self, expires_at: DateTime<Utc>) -> Result<SandboxRenewResponse> {
        self.sandboxes
            .renew_sandbox_expiration(&self.sandbox_id, expires_at)
            .await
    }

    pub async fn patch_metadata(
        &self,
        patch: HashMap<String, Option<String>>,
    ) -> Result<SandboxInfo> {
        self.sandboxes
            .patch_sandbox_metadata(&self.sandbox_id, patch)
            .await
    }

    pub async fn create_snapshot(&self, name: Option<String>) -> Result<SnapshotInfo> {
        self.sandboxes
            .create_snapshot(
                &self.sandbox_id,
                Some(crate::models::sandboxes::CreateSnapshotRequest { name }),
            )
            .await
    }

    pub async fn get_egress_policy(&self) -> Result<NetworkPolicy> {
        self.egress().await?.get_policy().await
    }

    pub async fn patch_egress_rules(&self, rules: Vec<NetworkRule>) -> Result<()> {
        self.egress().await?.patch_rules(rules).await
    }

    pub async fn delete_egress_rules(&self, targets: Vec<String>) -> Result<()> {
        self.egress().await?.delete_rules(targets).await
    }

    pub async fn pause(&self) -> Result<()> {
        self.sandboxes.pause_sandbox(&self.sandbox_id).await
    }

    /// Kill the sandbox and release SDK-owned transport handles.
    pub async fn kill(&self) -> Result<()> {
        let result = self.sandboxes.kill_sandbox(&self.sandbox_id).await;
        let _ = self.close().await;
        result
    }

    /// Alias for [`Sandbox::kill`] used by `async with` style callers.
    pub async fn destroy(&self) -> Result<()> {
        self.kill().await
    }

    /// Release SDK-owned transport resources (no server-side deletion).
    pub async fn close(&self) -> Result<()> {
        if self.config.owns_transport {
            // reqwest clients are reference-counted; dropping the shared
            // client closes idle connections when the last clone goes away.
        }
        Ok(())
    }

    pub async fn is_healthy(&self) -> bool {
        match self.health_service().await {
            Ok(health) => health.ping(&self.sandbox_id).await.unwrap_or(false),
            Err(_) => false,
        }
    }

    async fn health_service(&self) -> Result<Arc<dyn Health>> {
        Ok(self
            .factory
            .create_health_service(self.endpoint(DEFAULT_EXECD_PORT).await?))
    }

    async fn probe_health(&self) -> Result<bool> {
        Ok(self.is_healthy().await)
    }

    pub async fn check_ready(&self, timeout: Duration, polling_interval: Duration) -> Result<()> {
        let budget = ReadinessBudget::new(timeout, polling_interval)?;
        self.check_ready_with(budget).await
    }

    async fn check_ready_with(&self, mut budget: ReadinessBudget) -> Result<()> {
        let context = format!(
            "ConnectionConfig(domain={}, use_server_proxy={})",
            self.config.get_domain(),
            self.config.use_server_proxy
        );
        budget
            .health(|| self.probe_health(), &context, true)
            .await
    }

    // ------------------------------------------------------------------
    // Constructors
    // ------------------------------------------------------------------

    pub async fn create(mut options: SandboxCreateOptions) -> Result<Sandbox> {
        if options.image.is_none() == options.snapshot_id.is_none() {
            return Err(InvalidArgumentException::new(
                "Exactly one of image or snapshot_id must be specified",
            )
            .into());
        }
        if !options.skip_health_check {
            validate_polling_interval(options.health_check_polling_interval)?;
        }
        let mut config = options
            .connection_config
            .take()
            .unwrap_or_default()
            .with_transport_if_missing()?;

        let entrypoint = options
            .entrypoint
            .take()
            .unwrap_or_else(|| DEFAULT_ENTRYPOINT.iter().map(|item| item.to_string()).collect());
        let resource = options
            .resource
            .take()
            .unwrap_or_else(|| HashMap::from([("cpu".into(), "1".into()), ("memory".into(), "2Gi".into())]));

        let params = CreateSandboxParams {
            spec: options.image.clone(),
            entrypoint: Some(entrypoint),
            env: options.env.unwrap_or_default(),
            metadata: options.metadata.unwrap_or_default(),
            timeout: options.timeout,
            resource,
            network_policy: options.network_policy.clone(),
            extensions: options.extensions.unwrap_or_default(),
            volumes: options.volumes.clone(),
            platform: options.platform,
            secure_access: options.secure_access,
            snapshot_id: options.snapshot_id.clone(),
            credential_proxy: options.credential_proxy.clone(),
            resource_requests: options.resource_requests.clone(),
            lifecycle: options.lifecycle.clone(),
        };
        let startup_source = options
            .image
            .as_ref()
            .map(|image| image.image.clone())
            .or_else(|| options.snapshot_id.clone());

        Self::launch(
            config,
            startup_source,
            options,
            Default::default(),
            move |service| async move { service.create_sandbox(params).await },
        )
        .await
    }

    pub async fn create_from_template(
        template_id: &str,
        timeout: Duration,
        ready_timeout: Duration,
        metadata: Option<HashMap<String, String>>,
        network_policy: Option<NetworkPolicy>,
        extensions: Option<HashMap<String, String>>,
        connection_config: Option<ConnectionConfig>,
        health_check_polling_interval: Duration,
        skip_health_check: bool,
    ) -> Result<Sandbox> {
        if template_id.trim().is_empty() {
            return Err(InvalidArgumentException::new("Template ID must be specified").into());
        }
        if !skip_health_check {
            validate_polling_interval(health_check_polling_interval)?;
        }
        let config = connection_config
            .unwrap_or_default()
            .with_transport_if_missing()?;
        let template_id = template_id.to_string();
        let options = SandboxCreateOptions {
            timeout: Some(timeout),
            ready_timeout,
            health_check_polling_interval,
            skip_health_check,
            ..Default::default()
        };
        Self::launch(
            config,
            Some(format!("template:{template_id}")),
            options,
            SandboxOrigin::TEMPLATE.to_string(),
            move |service| {
                let template_id = template_id.clone();
                let metadata = metadata.clone();
                let network_policy = network_policy.clone();
                let extensions = extensions.clone();
                async move {
                    service
                        .create_sandbox_from_template(
                            &template_id,
                            timeout,
                            metadata,
                            network_policy,
                            extensions,
                        )
                        .await
                }
            },
        )
        .await
    }

    async fn launch<F, Fut>(
        config: ConnectionConfig,
        _startup_source: Option<String>,
        options: SandboxCreateOptions,
        origin: String,
        create_call: F,
    ) -> Result<Sandbox>
    where
        F: FnOnce(Arc<dyn Sandboxes>) -> Fut,
        Fut: std::future::Future<Output = Result<SandboxCreateResponse>>,
    {
        let factory = AdapterFactory::new(config.clone());
        let sandboxes = factory.create_sandbox_service();
        let response = create_call(sandboxes.clone()).await?;
        let sandbox = Sandbox::new(response.id.clone(), config, origin, factory, sandboxes);
        report_sandbox_create_metric(
            &ConnectMetrics::from(&sandbox.config),
            &sandbox.sandbox_id,
            None,
            Some(sandbox.origin.as_str()),
            None,
        );

        // Endpoint publication is always awaited; health checks are optional.
        let mut budget = ReadinessBudget::new(
            options.ready_timeout,
            options.health_check_polling_interval,
        )?;
        let sandbox_id = sandbox.sandbox_id.clone();
        let service = sandbox.sandboxes.clone();
        budget
            .endpoint(|| {
                let service = service.clone();
                let sandbox_id = sandbox_id.clone();
                let proxy = sandbox.config.use_server_proxy;
                async move {
                    service
                        .get_sandbox_endpoint(&sandbox_id, DEFAULT_EXECD_PORT, proxy)
                        .await
                }
            })
            .await?;
        if !options.skip_health_check {
            sandbox.check_ready_with(budget).await?;
        }
        Ok(sandbox)
    }

    /// Attach to an existing sandbox by id.
    pub async fn connect(
        sandbox_id: &str,
        connection_config: Option<ConnectionConfig>,
        ready_timeout: Duration,
        health_check_polling_interval: Duration,
        skip_health_check: bool,
    ) -> Result<Sandbox> {
        if sandbox_id.trim().is_empty() {
            return Err(InvalidArgumentException::new("Sandbox ID must be specified").into());
        }
        let config = connection_config
            .unwrap_or_default()
            .with_transport_if_missing()?;
        let factory = AdapterFactory::new(config.clone());
        let sandboxes = factory.create_sandbox_service();
        let sandbox = Sandbox::new(
            sandbox_id.to_string(),
            config,
            SandboxOrigin::UNKNOWN.to_string(),
            factory,
            sandboxes,
        );
        let mut budget = ReadinessBudget::new(ready_timeout, health_check_polling_interval)?;
        let service = sandbox.sandboxes.clone();
        let sandbox_id = sandbox.sandbox_id.clone();
        let proxy = sandbox.config.use_server_proxy;
        budget
            .endpoint(|| {
                let service = service.clone();
                let sandbox_id = sandbox_id.clone();
                async move {
                    service
                        .get_sandbox_endpoint(&sandbox_id, DEFAULT_EXECD_PORT, proxy)
                        .await
                }
            })
            .await?;
        if !skip_health_check {
            sandbox.check_ready_with(budget).await?;
        }
        Ok(sandbox)
    }

    /// Resume a paused sandbox, then wait for readiness.
    pub async fn resume(
        sandbox_id: &str,
        connection_config: Option<ConnectionConfig>,
        ready_timeout: Duration,
        health_check_polling_interval: Duration,
        skip_health_check: bool,
    ) -> Result<Sandbox> {
        let config = connection_config
            .unwrap_or_default()
            .with_transport_if_missing()?;
        let factory = AdapterFactory::new(config.clone());
        let sandboxes = factory.create_sandbox_service();
        sandboxes.resume_sandbox(sandbox_id).await?;
        let sandbox = Sandbox::new(
            sandbox_id.to_string(),
            config,
            SandboxOrigin::UNKNOWN.to_string(),
            factory,
            sandboxes,
        );
        let mut budget = ReadinessBudget::new(ready_timeout, health_check_polling_interval)?;
        let service = sandbox.sandboxes.clone();
        let sandbox_id = sandbox.sandbox_id.clone();
        let proxy = sandbox.config.use_server_proxy;
        budget
            .endpoint(|| {
                let service = service.clone();
                let sandbox_id = sandbox_id.clone();
                async move {
                    service
                        .get_sandbox_endpoint(&sandbox_id, DEFAULT_EXECD_PORT, proxy)
                        .await
                }
            })
            .await?;
        if !skip_health_check {
            sandbox.check_ready_with(budget).await?;
        }
        Ok(sandbox)
    }

    /// Build a readiness timeout with the Python-compatible message.
    pub fn ready_timeout_error(timeout: Duration) -> SandboxException {
        SandboxReadyTimeoutException::new(format!(
            "Sandbox health check timed out after {}s",
            timeout.as_secs_f64()
        ))
        .into()
    }
}

/// Adapter implementing `MetricsConnection` for the sandbox config.
struct ConnectMetrics {
    api_key: String,
    base_url: String,
    timeout: Duration,
    disabled: bool,
}

impl From<&ConnectionConfig> for ConnectMetrics {
    fn from(config: &ConnectionConfig) -> Self {
        Self {
            api_key: config.get_api_key(),
            base_url: config.get_base_url(),
            timeout: config.request_timeout,
            disabled: config.disable_metrics,
        }
    }
}

impl crate::internal::lifecycle_metrics::MetricsConnection for ConnectMetrics {
    fn get_api_key(&self) -> String {
        self.api_key.clone()
    }

    fn get_base_url(&self) -> String {
        self.base_url.clone()
    }

    fn request_timeout(&self) -> Duration {
        self.timeout
    }

    fn metrics_disabled(&self) -> bool {
        self.disabled
    }
}
