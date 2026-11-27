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

    async fn run_background(
        &self,
        code: &str,
        opts: Option<IsolatedRunOpts>,
    ) -> Result<IsolatedBackgroundRun>;

    async fn run_status(&self, run_id: &str) -> Result<IsolatedRunStatus>;

    async fn run_logs(&self, run_id: &str, cursor: i64) -> Result<IsolatedRunLogs>;

    async fn get(&self) -> Result<IsolatedSessionState>;

    async fn delete(&self) -> Result<()>;
}

/// Keyword-argument bundle for [`IsolationService::run_once`].
#[derive(Debug, Clone)]
pub struct RunOnceParams {
    pub workspace: String,
    pub workspace_mode: Option<String>,
    pub opts: Option<IsolatedRunOpts>,
    pub handlers: Option<ExecutionHandlers>,
    pub profile: Option<String>,
    pub share_net: Option<bool>,
    pub binds: Option<Vec<BindMount>>,
}

/// Service for managing namespace-isolated bash sessions.
#[async_trait]
pub trait IsolationService: Send + Sync {
    async fn create(&self, request: CreateIsolatedSessionRequest) -> Result<Arc<dyn IsolationSession>>;

