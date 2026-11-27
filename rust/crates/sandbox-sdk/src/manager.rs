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
