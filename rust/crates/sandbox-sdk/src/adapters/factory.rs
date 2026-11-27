//! Port of `opensandbox/adapters/factory.py`.
//!
//! All adapters share the `ConnectionConfig` transport so pooling, proxying and
//! retry behaviour stay consistent across services.

use std::sync::Arc;

use crate::adapters::command_adapter::CommandsAdapter;
use crate::adapters::diagnostics_adapter::DiagnosticsAdapter;
use crate::adapters::egress_adapter::EgressAdapter;
use crate::adapters::filesystem_adapter::FilesystemAdapter;
use crate::adapters::health_adapter::HealthAdapter;
use crate::adapters::isolated_adapter::IsolatedSessionsAdapter;
use crate::adapters::metrics_adapter::MetricsAdapter;
use crate::adapters::network_policy_adapter::NetworkPolicyAdapter;
use crate::adapters::sandboxes_adapter::SandboxesAdapter;
use crate::config::ConnectionConfig;
use crate::models::sandboxes::SandboxEndpoint;
use crate::services::command::Commands;
use crate::services::diagnostics::Diagnostics;
use crate::services::egress::Egress;
use crate::services::filesystem::Filesystem;
use crate::services::health::Health;
use crate::services::isolated::IsolationService;
use crate::services::metrics::Metrics;
use crate::services::sandbox::Sandboxes;

/// Factory responsible for creating service adapters.
#[derive(Debug, Clone)]
pub struct AdapterFactory {
    pub connection_config: ConnectionConfig,
}

impl AdapterFactory {
    pub fn new(connection_config: ConnectionConfig) -> Self {
        Self { connection_config }
    }

    pub fn create_sandbox_service(&self) -> Arc<dyn Sandboxes> {
        Arc::new(SandboxesAdapter::new(self.connection_config.clone()))
    }

    pub fn create_diagnostics_service(&self) -> Arc<dyn Diagnostics> {
        Arc::new(DiagnosticsAdapter::new(self.connection_config.clone()))
    }

    pub fn create_filesystem_service(&self, endpoint: SandboxEndpoint) -> Arc<dyn Filesystem> {
        Arc::new(FilesystemAdapter::new(
            self.connection_config.clone(),
            endpoint,
        ))
    }

    pub fn create_command_service(&self, endpoint: SandboxEndpoint) -> Arc<dyn Commands> {
        Arc::new(CommandsAdapter::new(
            self.connection_config.clone(),
            endpoint,
        ))
    }

    pub fn create_egress_service(&self, endpoint: SandboxEndpoint) -> Arc<dyn Egress> {
        Arc::new(EgressAdapter::new(
            self.connection_config.clone(),
            endpoint,
        ))
    }

    /// Lifecycle control-plane network policy service (template-origin sandboxes).
    pub fn create_network_policy_service(&self, sandbox_id: impl Into<String>) -> Arc<dyn Egress> {
        Arc::new(NetworkPolicyAdapter::new(
            self.connection_config.clone(),
            sandbox_id.into(),
        ))
    }

    pub fn create_health_service(&self, endpoint: SandboxEndpoint) -> Arc<dyn Health> {
        Arc::new(HealthAdapter::new(
            self.connection_config.clone(),
            endpoint,
        ))
    }

    pub fn create_metrics_service(&self, endpoint: SandboxEndpoint) -> Arc<dyn Metrics> {
        Arc::new(MetricsAdapter::new(
            self.connection_config.clone(),
            endpoint,
        ))
    }

    pub fn create_isolated_session_service(
        &self,
        endpoint: SandboxEndpoint,
    ) -> Arc<dyn IsolationService> {
        Arc::new(IsolatedSessionsAdapter::new(
            self.connection_config.clone(),
            endpoint,
        ))
    }
}
