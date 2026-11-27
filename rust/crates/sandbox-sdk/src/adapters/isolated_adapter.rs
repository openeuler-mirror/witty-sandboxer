//! Port of `opensandbox/adapters/isolated_adapter.py`.

use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use reqwest::Method;

use crate::adapters::converter::execution_converter::ExecutionConverter;
use crate::adapters::converter::execution_event_dispatcher::ExecutionEventDispatcher;
use crate::adapters::converter::response_handler::{ensure_success, parse_json};
use crate::adapters::isolated_filesystem_adapter::build_isolated_filesystem;
use crate::adapters::sse::LegacyJsonSseNormalizer;
use crate::adapters::{quote_path_segment, require_client, send_request};
use crate::config::ConnectionConfig;
use crate::exceptions::{Result, SandboxException};
use crate::models::execd::{Execution, ExecutionHandlers};
use crate::models::isolated::{
    CreateIsolatedSessionRequest, IsolatedBackgroundRun, IsolatedCapabilities, IsolatedRunLogs,
    IsolatedRunOpts, IsolatedRunStatus, IsolatedSessionInfo, IsolatedSessionState,
    IsolatedSessionSummary,
};
use crate::models::sandboxes::SandboxEndpoint;
use crate::services::filesystem::Filesystem;
use crate::services::isolated::{IsolationService, IsolationSession};

fn decode<T: serde::de::DeserializeOwned>(value: serde_json::Value) -> Result<T> {
    serde_json::from_value(value).map_err(|error| SandboxException::new(error.to_string()))
}

/// Shared request helper for the isolated session endpoints.
struct IsolatedClient {
    config: ConnectionConfig,
    endpoint: SandboxEndpoint,
}

impl IsolatedClient {
    fn url(&self, path: &str) -> String {
        format!("{}{}", self.endpoint.endpoint.trim_end_matches('/'), path)
    }

    fn headers(&self) -> HashMap<String, String> {
        self.endpoint.build_request_headers(&self.config)
    }

    async fn request(
        &self,
        method: Method,
        path: &str,
        body: Option<serde_json::Value>,
    ) -> Result<serde_json::Value> {
        let client = require_client(&self.config)?;
        let response = send_request(
            &client,
            method,
            self.url(path),
            &self.config.retry_policy,
            self.headers(),
            body,
        )
        .await?;
        let response = ensure_success(response).await?;
        if response.status() == reqwest::StatusCode::NO_CONTENT {
            return Ok(serde_json::Value::Null);
        }
        parse_json(response).await
    }

    async fn run_stream(
        &self,
        path: &str,
        body: serde_json::Value,
        handlers: Option<ExecutionHandlers>,
    ) -> Result<Execution> {
        use futures::StreamExt;
        let client = require_client(&self.config)?;
        let response = send_request(
            &client,
            Method::POST,
            self.url(path),
            &self.config.retry_policy,
            self.headers(),
            Some(body),
        )
        .await?;
        let response = ensure_success(response).await?;
        let mut dispatcher =
            ExecutionEventDispatcher::new(ExecutionConverter::new_execution(), handlers);
        let mut normalizer = LegacyJsonSseNormalizer::new();
        let mut buffer = String::new();
        let mut stream = response.bytes_stream();
        while let Some(chunk) = stream.next().await {
            let chunk = chunk
                .map_err(|error| SandboxException::new(format!("stream error: {error}")))?;
            buffer.push_str(&normalizer.feed(&String::from_utf8_lossy(&chunk)));
            for event in crate::adapters::sse::drain_events(&mut buffer) {
                let node = ExecutionConverter::parse_event_node(&event.data)?;
                dispatcher.dispatch(node).await;
            }
        }
        Ok(dispatcher.execution)
    }
}

/// Handle to one isolated bash session.
pub struct IsolatedSessionImpl {
    client: Arc<IsolatedClient>,
    info: IsolatedSessionInfo,
    files: Arc<dyn Filesystem>,
}

impl IsolatedSessionImpl {
    fn new(client: Arc<IsolatedClient>, info: IsolatedSessionInfo) -> Self {
        let files = build_isolated_filesystem(
            client.config.clone(),
            client.endpoint.clone(),
            &info.session_id,
        );
        Self {
            client,
            info,
            files,
        }
    }

    fn session_path(&self, suffix: &str) -> String {
        format!(
            "/isolated/sessions/{}{suffix}",
            quote_path_segment(&self.info.session_id)
        )
    }

    fn run_body(code: &str, opts: Option<&IsolatedRunOpts>) -> serde_json::Value {
        let mut body = serde_json::json!({ "code": code });
        if let Some(opts) = opts {
            if let Some(envs) = &opts.envs {
                body["envs"] = serde_json::json!(envs);
            }
            if let Some(timeout) = opts.timeout_seconds {
                body["timeout"] = serde_json::json!(timeout);
            }
        }
        body
    }
}

#[async_trait]
impl IsolationSession for IsolatedSessionImpl {
    fn session_id(&self) -> &str {
        &self.info.session_id
    }

    fn info(&self) -> &IsolatedSessionInfo {
        &self.info
    }

    fn files(&self) -> Arc<dyn Filesystem> {
        self.files.clone()
    }

    async fn run(
        &self,
        code: &str,
        opts: Option<IsolatedRunOpts>,
        handlers: Option<ExecutionHandlers>,
    ) -> Result<Execution> {
        let body = Self::run_body(code, opts.as_ref());
        self.client
            .run_stream(&self.session_path("/run"), body, handlers)
            .await
    }

    async fn run_background(
        &self,
        code: &str,
        opts: Option<IsolatedRunOpts>,
    ) -> Result<IsolatedBackgroundRun> {
        let body = Self::run_body(code, opts.as_ref());
        let value = self
            .client
            .request(Method::POST, &self.session_path("/runs"), Some(body))
            .await?;
        decode(value)
    }

    async fn run_status(&self, run_id: &str) -> Result<IsolatedRunStatus> {
        let value = self
            .client
            .request(
                Method::GET,
                &self.session_path(&format!("/runs/{}", quote_path_segment(run_id))),
                None,
            )
            .await?;
        decode(value)
    }

    async fn run_logs(&self, run_id: &str, cursor: i64) -> Result<IsolatedRunLogs> {
        let value = self
            .client
            .request(
                Method::GET,
                &self.session_path(&format!(
                    "/runs/{}/logs?cursor={cursor}",
                    quote_path_segment(run_id)
                )),
                None,
            )
            .await?;
        decode(value)
    }

    async fn get(&self) -> Result<IsolatedSessionState> {
        let value = self
            .client
            .request(Method::GET, &self.session_path(""), None)
            .await?;
        decode(value)
    }

    async fn delete(&self) -> Result<()> {
        self.client
            .request(Method::DELETE, &self.session_path(""), None)
            .await
            .map(|_| ())
    }
}

/// Service managing namespace-isolated bash sessions.
pub struct IsolatedSessionsAdapter {
    client: Arc<IsolatedClient>,
}

impl IsolatedSessionsAdapter {
    pub fn new(config: ConnectionConfig, endpoint: SandboxEndpoint) -> Self {
        Self {
            client: Arc::new(IsolatedClient { config, endpoint }),
        }
    }
}

#[async_trait]
impl IsolationService for IsolatedSessionsAdapter {
    async fn create(
        &self,
        request: CreateIsolatedSessionRequest,
    ) -> Result<Arc<dyn IsolationSession>> {
        let value = self
            .client
            .request(
                Method::POST,
                "/isolated/sessions",
                Some(serde_json::json!(request)),
            )
            .await?;
        let info: IsolatedSessionInfo = decode(value)?;
        Ok(Arc::new(IsolatedSessionImpl::new(self.client.clone(), info)))
    }

    async fn attach(&self, session_id: &str) -> Result<Arc<dyn IsolationSession>> {
        let value = self
            .client
            .request(
                Method::GET,
                &format!("/isolated/sessions/{}", quote_path_segment(session_id)),
                None,
            )
            .await?;
        let state: IsolatedSessionState = decode(value)?;
        let info = IsolatedSessionInfo {
            session_id: session_id.to_string(),
            created_at: state.created_at,
            profile: state.profile,
            workspace: state.workspace,
            extra_writable: state.extra_writable,
            binds: state.binds,
            share_net: state.share_net,
            env_passthrough: state.env_passthrough,
            uid: state.uid,
            gid: state.gid,
            uid_mode: state.uid_mode,
            idle_timeout_seconds: state.idle_timeout_seconds,
        };
        Ok(Arc::new(IsolatedSessionImpl::new(self.client.clone(), info)))
    }

    async fn capabilities(&self) -> Result<IsolatedCapabilities> {
        let value = self
            .client
            .request(Method::GET, "/isolated/capabilities", None)
            .await?;
        decode(value)
    }

    async fn list(&self) -> Result<Vec<IsolatedSessionSummary>> {
        let value = self
            .client
            .request(Method::GET, "/isolated/sessions", None)
            .await?;
        decode(value)
    }
}
