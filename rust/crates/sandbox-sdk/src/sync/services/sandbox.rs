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

