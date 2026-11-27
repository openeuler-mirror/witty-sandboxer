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
