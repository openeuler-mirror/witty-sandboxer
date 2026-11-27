//! Port of `opensandbox/manager.py` (`SandboxManager`).

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Utc};

use crate::adapters::factory::AdapterFactory;
use crate::config::ConnectionConfig;
use crate::exceptions::{Result, SandboxException};
use crate::models::sandboxes::{
    CreateSnapshotRequest, PagedSandboxInfos, PagedSnapshotInfos, SandboxFilter, SandboxInfo,
    SandboxRenewResponse, SnapshotFilter, SnapshotInfo,
};
use crate::models::templates::{CreateTemplateRequest, PagedTemplateInfos, TemplateFilter, TemplateInfo};
use crate::sandbox::{Sandbox, SandboxCreateOptions};
use crate::services::sandbox::CreateSandboxParams;
use crate::services::sandbox::Sandboxes;

/// Lifecycle manager sharing one [`ConnectionConfig`] across operations.
pub struct SandboxManager {
    config: ConnectionConfig,
    factory: AdapterFactory,
    sandboxes: Arc<dyn Sandboxes>,
}

impl SandboxManager {
    pub fn new(config: Option<ConnectionConfig>) -> Result<Self> {
        let config = config.unwrap_or_default().with_transport_if_missing()?;
        let factory = AdapterFactory::new(config.clone());
        let sandboxes = factory.create_sandbox_service();
        Ok(Self {
            config,
            factory,
            sandboxes,
        })
    }

    pub fn connection_config(&self) -> &ConnectionConfig {
        &self.config
    }

    /// Create a sandbox and return a ready-to-use handle.
    pub async fn create(&self, mut options: SandboxCreateOptions) -> Result<Sandbox> {
        options.connection_config = Some(self.config.clone());
        Sandbox::create(options).await
    }

    pub async fn create_from_params(&self, params: CreateSandboxParams) -> Result<String> {
        Ok(self.sandboxes.create_sandbox(params).await?.id)
    }

    pub async fn list_sandbox_infos(&self, filter: SandboxFilter) -> Result<PagedSandboxInfos> {
        self.sandboxes.list_sandboxes(filter).await
    }

    pub async fn get_sandbox_info(&self, sandbox_id: &str) -> Result<SandboxInfo> {
        self.sandboxes.get_sandbox_info(sandbox_id).await
    }

    pub async fn get_diagnostic_logs(
        &self,
        sandbox_id: &str,
        scope: &str,
    ) -> Result<crate::models::diagnostics::DiagnosticContent> {
        self.factory
            .create_diagnostics_service()
            .get_logs(&format!("{sandbox_id}:{scope}"))
            .await
    }

    pub async fn get_diagnostic_events(
        &self,
        sandbox_id: &str,
        scope: &str,
    ) -> Result<crate::models::diagnostics::DiagnosticContent> {
        self.factory
            .create_diagnostics_service()
            .get_events(&format!("{sandbox_id}:{scope}"))
            .await
    }

    pub async fn patch_sandbox_metadata(
        &self,
        sandbox_id: &str,
        patch: HashMap<String, Option<String>>,
    ) -> Result<SandboxInfo> {
        self.sandboxes.patch_sandbox_metadata(sandbox_id, patch).await
