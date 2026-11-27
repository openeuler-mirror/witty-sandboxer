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
