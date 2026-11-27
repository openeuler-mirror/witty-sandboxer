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
