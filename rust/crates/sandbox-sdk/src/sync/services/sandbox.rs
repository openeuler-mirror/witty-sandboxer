//! Port of `opensandbox/sync/services/sandbox.py` (`SandboxesSync`).
//!
//! Blocking mirror of [`crate::services::sandbox::Sandboxes`]. The canonical
//! implementation is the async trait; [`BlockingSandboxes`] adapts it by
//! driving each future on the shared sync runtime.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Utc};

use crate::exceptions::Result;
use crate::models::sandboxes::{
    CreateSnapshotRequest, NetworkPolicy, PagedSandboxInfos, PagedSnapshotInfos,
    SandboxCreateResponse, SandboxEndpoint, SandboxFilter, SandboxInfo, SandboxRenewResponse,
    SnapshotFilter, SnapshotInfo,
};
use crate::models::templates::{
    CreateTemplateRequest, PagedTemplateInfos, TemplateFilter, TemplateInfo,
};
use crate::services::sandbox::{CreateSandboxParams, Sandboxes};
use crate::sync::block_on;

/// Blocking sandbox lifecycle service (`SandboxesSync`).
pub trait SandboxesSync: Send + Sync {
    fn create_sandbox(&self, params: CreateSandboxParams) -> Result<SandboxCreateResponse>;

    fn create_sandbox_from_template(
        &self,
        template_id: &str,
        timeout: Duration,
        metadata: Option<HashMap<String, String>>,
        network_policy: Option<NetworkPolicy>,
        extensions: Option<HashMap<String, String>>,
    ) -> Result<SandboxCreateResponse>;

    fn get_sandbox_info(&self, sandbox_id: &str) -> Result<SandboxInfo>;

    fn list_sandboxes(&self, filter: SandboxFilter) -> Result<PagedSandboxInfos>;

    fn patch_sandbox_metadata(
        &self,
        sandbox_id: &str,
        patch: HashMap<String, Option<String>>,
    ) -> Result<SandboxInfo>;

    fn get_sandbox_endpoint(
        &self,
        sandbox_id: &str,
        port: u16,
        use_server_proxy: bool,
    ) -> Result<SandboxEndpoint>;

    fn get_signed_sandbox_endpoint(
        &self,
        sandbox_id: &str,
        port: u16,
        expires: i64,
        use_server_proxy: bool,
    ) -> Result<SandboxEndpoint>;

    fn pause_sandbox(&self, sandbox_id: &str) -> Result<()>;

    fn resume_sandbox(&self, sandbox_id: &str) -> Result<()>;

    fn renew_sandbox_expiration(
        &self,
        sandbox_id: &str,
        new_expiration_time: DateTime<Utc>,
    ) -> Result<SandboxRenewResponse>;

    fn kill_sandbox(&self, sandbox_id: &str) -> Result<()>;

    fn create_snapshot(
        &self,
        sandbox_id: &str,
        request: Option<CreateSnapshotRequest>,
    ) -> Result<SnapshotInfo>;

    fn get_snapshot(&self, snapshot_id: &str) -> Result<SnapshotInfo>;

    fn list_snapshots(&self, filter: SnapshotFilter) -> Result<PagedSnapshotInfos>;

    fn delete_snapshot(&self, snapshot_id: &str) -> Result<()>;

    fn create_template(&self, request: CreateTemplateRequest) -> Result<TemplateInfo>;

    fn get_template(&self, template_id: &str) -> Result<TemplateInfo>;

    fn list_templates(&self, filter: TemplateFilter) -> Result<PagedTemplateInfos>;

    fn delete_template(&self, template_id: &str) -> Result<()>;

    fn invalidate_endpoint_cache(&self, sandbox_id: &str);
}

/// Blocking adapter over any async [`Sandboxes`] implementation.
pub struct BlockingSandboxes {
    inner: Arc<dyn Sandboxes>,
}

impl BlockingSandboxes {
    pub fn new(inner: Arc<dyn Sandboxes>) -> Self {
        Self { inner }
    }

    pub fn inner(&self) -> &Arc<dyn Sandboxes> {
        &self.inner
    }
}

impl SandboxesSync for BlockingSandboxes {
    fn create_sandbox(&self, params: CreateSandboxParams) -> Result<SandboxCreateResponse> {
        block_on(self.inner.create_sandbox(params))
    }

    fn create_sandbox_from_template(
        &self,
        template_id: &str,
        timeout: Duration,
        metadata: Option<HashMap<String, String>>,
        network_policy: Option<NetworkPolicy>,
        extensions: Option<HashMap<String, String>>,
    ) -> Result<SandboxCreateResponse> {
        block_on(self.inner.create_sandbox_from_template(
            template_id,
            timeout,
            metadata,
            network_policy,
            extensions,
        ))
    }

    fn get_sandbox_info(&self, sandbox_id: &str) -> Result<SandboxInfo> {
        block_on(self.inner.get_sandbox_info(sandbox_id))
    }

    fn list_sandboxes(&self, filter: SandboxFilter) -> Result<PagedSandboxInfos> {
        block_on(self.inner.list_sandboxes(filter))
    }

    fn patch_sandbox_metadata(
        &self,
        sandbox_id: &str,
        patch: HashMap<String, Option<String>>,
    ) -> Result<SandboxInfo> {
        block_on(self.inner.patch_sandbox_metadata(sandbox_id, patch))
    }

    fn get_sandbox_endpoint(
        &self,
        sandbox_id: &str,
        port: u16,
        use_server_proxy: bool,
    ) -> Result<SandboxEndpoint> {
        block_on(self.inner.get_sandbox_endpoint(sandbox_id, port, use_server_proxy))
    }

    fn get_signed_sandbox_endpoint(
        &self,
        sandbox_id: &str,
        port: u16,
        expires: i64,
        use_server_proxy: bool,
    ) -> Result<SandboxEndpoint> {
        block_on(
            self.inner
                .get_signed_sandbox_endpoint(sandbox_id, port, expires, use_server_proxy),
        )
    }

    fn pause_sandbox(&self, sandbox_id: &str) -> Result<()> {
        block_on(self.inner.pause_sandbox(sandbox_id))
    }

    fn resume_sandbox(&self, sandbox_id: &str) -> Result<()> {
        block_on(self.inner.resume_sandbox(sandbox_id))
    }

    fn renew_sandbox_expiration(
        &self,
        sandbox_id: &str,
        new_expiration_time: DateTime<Utc>,
    ) -> Result<SandboxRenewResponse> {
        block_on(
            self.inner
                .renew_sandbox_expiration(sandbox_id, new_expiration_time),
        )
    }

    fn kill_sandbox(&self, sandbox_id: &str) -> Result<()> {
        block_on(self.inner.kill_sandbox(sandbox_id))
    }

    fn create_snapshot(
        &self,
        sandbox_id: &str,
        request: Option<CreateSnapshotRequest>,
    ) -> Result<SnapshotInfo> {
        block_on(self.inner.create_snapshot(sandbox_id, request))
    }

    fn get_snapshot(&self, snapshot_id: &str) -> Result<SnapshotInfo> {
        block_on(self.inner.get_snapshot(snapshot_id))
    }

    fn list_snapshots(&self, filter: SnapshotFilter) -> Result<PagedSnapshotInfos> {
        block_on(self.inner.list_snapshots(filter))
    }

    fn delete_snapshot(&self, snapshot_id: &str) -> Result<()> {
        block_on(self.inner.delete_snapshot(snapshot_id))
    }

    fn create_template(&self, request: CreateTemplateRequest) -> Result<TemplateInfo> {
        block_on(self.inner.create_template(request))
    }

    fn get_template(&self, template_id: &str) -> Result<TemplateInfo> {
        block_on(self.inner.get_template(template_id))
    }

    fn list_templates(&self, filter: TemplateFilter) -> Result<PagedTemplateInfos> {
        block_on(self.inner.list_templates(filter))
    }

    fn delete_template(&self, template_id: &str) -> Result<()> {
        block_on(self.inner.delete_template(template_id))
    }

    fn invalidate_endpoint_cache(&self, sandbox_id: &str) {
        self.inner.invalidate_endpoint_cache(sandbox_id);
    }
}
