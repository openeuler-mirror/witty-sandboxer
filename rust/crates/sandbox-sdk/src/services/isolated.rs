//! Port of `opensandbox/services/isolated.py` (`IsolationSession` /
//! `IsolationService` Protocols + `IsolationServiceMixin`).

use std::sync::Arc;

use async_trait::async_trait;

use crate::exceptions::Result;
use crate::models::execd::{Execution, ExecutionHandlers};
use crate::models::isolated::{
    BindMount, CreateIsolatedSessionRequest, IsolatedBackgroundRun, IsolatedCapabilities,
    IsolatedRunLogs, IsolatedRunOpts, IsolatedRunStatus, IsolatedSessionInfo,
    IsolatedSessionState, IsolatedSessionSummary, IsolatedWorkspaceSpec,
};
use crate::services::filesystem::Filesystem;

/// Handle to a single isolated bash session.
#[async_trait]
pub trait IsolationSession: Send + Sync {
    fn session_id(&self) -> &str;

    fn info(&self) -> &IsolatedSessionInfo;

    fn files(&self) -> Arc<dyn Filesystem>;

    async fn run(
        &self,
        code: &str,
        opts: Option<IsolatedRunOpts>,
        handlers: Option<ExecutionHandlers>,
    ) -> Result<Execution>;

