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
