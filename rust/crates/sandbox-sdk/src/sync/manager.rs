//! Port of `opensandbox/sync/manager.py` (`SandboxManagerSync`).
//!
//! Blocking wrapper around [`crate::manager::SandboxManager`]. The async
//! manager is canonical; this adapter drives its futures on the shared runtime.

use std::collections::HashMap;
use std::time::Duration;

use chrono::{DateTime, Utc};

use crate::config::ConnectionConfig;
use crate::exceptions::Result;
use crate::manager::SandboxManager;
use crate::models::diagnostics::DiagnosticContent;
use crate::models::sandboxes::{
    PagedSandboxInfos, PagedSnapshotInfos, SandboxFilter, SandboxInfo, SandboxRenewResponse,
    SnapshotFilter, SnapshotInfo,
};
use crate::models::templates::{CreateTemplateRequest, PagedTemplateInfos, TemplateFilter, TemplateInfo};
use crate::sandbox::SandboxCreateOptions;
use crate::services::sandbox::CreateSandboxParams;
use crate::sync::block_on;
use crate::sync::sandbox::SandboxSync;

/// Blocking lifecycle manager (`SandboxManagerSync`).
pub struct SandboxManagerSync {
    inner: SandboxManager,
}

impl SandboxManagerSync {
    pub fn new(config: Option<ConnectionConfig>) -> Result<Self> {
        Ok(Self {
            inner: SandboxManager::new(config)?,
        })
    }

    pub fn as_async(&self) -> &SandboxManager {
        &self.inner
    }

    pub fn connection_config(&self) -> &ConnectionConfig {
        self.inner.connection_config()
    }

    pub fn create(&self, mut options: SandboxCreateOptions) -> Result<SandboxSync> {
        options.connection_config = Some(self.inner.connection_config().clone());
        block_on(self.inner.create(options)).map(SandboxSync::from_async)
    }

    pub fn create_from_params(&self, params: CreateSandboxParams) -> Result<String> {
        block_on(self.inner.create_from_params(params))
    }

    pub fn list_sandbox_infos(&self, filter: SandboxFilter) -> Result<PagedSandboxInfos> {
        block_on(self.inner.list_sandbox_infos(filter))
    }

    pub fn get_sandbox_info(&self, sandbox_id: &str) -> Result<SandboxInfo> {
        block_on(self.inner.get_sandbox_info(sandbox_id))
    }

    pub fn get_diagnostic_logs(
        &self,
        sandbox_id: &str,
        scope: &str,
    ) -> Result<DiagnosticContent> {
        block_on(self.inner.get_diagnostic_logs(sandbox_id, scope))
    }

    pub fn get_diagnostic_events(
        &self,
        sandbox_id: &str,
        scope: &str,
    ) -> Result<DiagnosticContent> {
        block_on(self.inner.get_diagnostic_events(sandbox_id, scope))
    }

    pub fn patch_sandbox_metadata(
        &self,
        sandbox_id: &str,
        patch: HashMap<String, Option<String>>,
    ) -> Result<SandboxInfo> {
        block_on(self.inner.patch_sandbox_metadata(sandbox_id, patch))
    }

    pub fn kill_sandbox(&self, sandbox_id: &str) -> Result<()> {
        block_on(self.inner.kill_sandbox(sandbox_id))
    }

    pub fn renew_sandbox(
        &self,
        sandbox_id: &str,
        timeout: Duration,
    ) -> Result<SandboxRenewResponse> {
        block_on(self.inner.renew_sandbox(sandbox_id, timeout))
    }

    pub fn renew_sandbox_until(
        &self,
        sandbox_id: &str,
        expires_at: DateTime<Utc>,
    ) -> Result<SandboxRenewResponse> {
        block_on(self.inner.renew_sandbox_until(sandbox_id, expires_at))
    }

    pub fn pause_sandbox(&self, sandbox_id: &str) -> Result<()> {
        block_on(self.inner.pause_sandbox(sandbox_id))
    }

    pub fn resume_sandbox(&self, sandbox_id: &str) -> Result<()> {
        block_on(self.inner.resume_sandbox(sandbox_id))
    }

    pub fn create_snapshot(&self, sandbox_id: &str, name: Option<String>) -> Result<SnapshotInfo> {
        block_on(self.inner.create_snapshot(sandbox_id, name))
    }

    pub fn get_snapshot(&self, snapshot_id: &str) -> Result<SnapshotInfo> {
        block_on(self.inner.get_snapshot(snapshot_id))
    }

    pub fn list_snapshots(&self, filter: SnapshotFilter) -> Result<PagedSnapshotInfos> {
        block_on(self.inner.list_snapshots(filter))
    }

    pub fn delete_snapshot(&self, snapshot_id: &str) -> Result<()> {
        block_on(self.inner.delete_snapshot(snapshot_id))
    }

    pub fn create_template(&self, request: CreateTemplateRequest) -> Result<TemplateInfo> {
        block_on(self.inner.create_template(request))
    }

    pub fn get_template(&self, template_id: &str) -> Result<TemplateInfo> {
        block_on(self.inner.get_template(template_id))
    }

    pub fn list_templates(&self, filter: TemplateFilter) -> Result<PagedTemplateInfos> {
        block_on(self.inner.list_templates(filter))
    }

    pub fn delete_template(&self, template_id: &str) -> Result<()> {
        block_on(self.inner.delete_template(template_id))
    }

    pub fn close(&self) -> Result<()> {
        block_on(self.inner.close())
    }

    pub fn require_sandbox_id(sandbox_id: &str) -> Result<String> {
        SandboxManager::require_sandbox_id(sandbox_id)
    }
}
