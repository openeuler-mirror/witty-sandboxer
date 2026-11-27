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
