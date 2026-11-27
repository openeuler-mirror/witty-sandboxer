//! Port of `opensandbox/adapters/filesystem_adapter.py`.
//!
//! execd filesystem plane (`/files/*`). Requests are byte-exact mirrors of the
//! Python adapter; `read_bytes_stream` returns the raw response stream.

use std::collections::HashMap;

use async_trait::async_trait;
use bytes::Bytes;
use futures::{Stream, StreamExt};
use reqwest::Method;

use crate::adapters::converter::filesystem_model_converter::FilesystemModelConverter;
use crate::adapters::converter::response_handler::{ensure_success, parse_json};
use crate::adapters::{require_client, send_request};
use crate::config::ConnectionConfig;
use crate::exceptions::{Result, SandboxException};
use crate::models::filesystem::{
    ContentReplaceEntry, ContentReplaceResult, DirectoryListEntry, EntryInfo, MoveEntry,
    SearchEntry, SetPermissionEntry, WriteData, WriteEntry,
};
use crate::models::sandboxes::SandboxEndpoint;
use crate::services::filesystem::{Filesystem, WriteFileData};

pub struct FilesystemAdapter {
    config: ConnectionConfig,
    endpoint: SandboxEndpoint,
    extra_headers: HashMap<String, String>,
}

impl FilesystemAdapter {
    pub fn new(config: ConnectionConfig, endpoint: SandboxEndpoint) -> Self {
        Self {
            config,
            endpoint,
            extra_headers: HashMap::new(),
        }
    }

    /// Isolated-session variant: adds per-session routing headers.
    pub fn with_headers(mut self, headers: HashMap<String, String>) -> Self {
        self.extra_headers = headers;
        self
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.endpoint.endpoint.trim_end_matches('/'), path)
    }

    fn headers(&self) -> HashMap<String, String> {
        let mut headers = self.endpoint.build_request_headers(&self.config);
        headers.extend(self.extra_headers.clone());
        headers
    }

    fn content_query(path: &str, offset: Option<i64>, limit: Option<i64>) -> String {
        let mut query = format!("/files/content?path={}", super::quote_path_segment(path));
        if let Some(offset) = offset {
            query.push_str(&format!("&offset={offset}"));
        }
        if let Some(limit) = limit {
            query.push_str(&format!("&limit={limit}"));
        }
        query
    }

    async fn read_response(
        &self,
        path: &str,
        range_header: Option<&str>,
        offset: Option<i64>,
        limit: Option<i64>,
    ) -> Result<reqwest::Response> {
        let client = require_client(&self.config)?;
        let mut headers = self.headers();
        if let Some(range) = range_header {
            headers.insert("Range".to_string(), range.to_string());
        }
        let response = send_request(
            &client,
            Method::GET,
            self.url(&Self::content_query(path, offset, limit)),
            &self.config.retry_policy,
            headers,
            None,
        )
        .await?;
        ensure_success(response).await
    }

    async fn post_json(&self, path: &str, body: serde_json::Value) -> Result<serde_json::Value> {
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
        if response.status() == reqwest::StatusCode::NO_CONTENT {
            return Ok(serde_json::Value::Null);
        }
        parse_json(response).await
    }
}

#[async_trait]
impl Filesystem for FilesystemAdapter {
    async fn read_file(
        &self,
        path: &str,
        encoding: &str,
        range_header: Option<&str>,
        offset: Option<i64>,
        limit: Option<i64>,
    ) -> Result<String> {
        if range_header.is_some() && (offset.is_some() || limit.is_some()) {
            return Err(SandboxException::new(
                "range_header is mutually exclusive with offset/limit",
