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
            ));
        }
        let response = self.read_response(path, range_header, offset, limit).await?;
        let bytes = response
            .bytes()
            .await
            .map_err(|error| SandboxException::new(format!("failed to read file: {error}")))?;
        if encoding.eq_ignore_ascii_case("utf-8") || encoding.eq_ignore_ascii_case("utf8") {
            String::from_utf8(bytes.to_vec())
                .map_err(|error| SandboxException::new(format!("invalid UTF-8 content: {error}")))
        } else {
            Ok(String::from_utf8_lossy(&bytes).to_string())
        }
    }

    async fn read_bytes(
        &self,
        path: &str,
        range_header: Option<&str>,
        offset: Option<i64>,
        limit: Option<i64>,
    ) -> Result<Bytes> {
        let response = self.read_response(path, range_header, offset, limit).await?;
        response
            .bytes()
            .await
            .map_err(|error| SandboxException::new(format!("failed to read file: {error}")))
    }

    async fn read_bytes_stream(
        &self,
        path: &str,
        _chunk_size: usize,
        range_header: Option<&str>,
        offset: Option<i64>,
        limit: Option<i64>,
    ) -> Result<Box<dyn Stream<Item = Result<Bytes>> + Send + Unpin>> {
        let response = self.read_response(path, range_header, offset, limit).await?;
        let stream = response.bytes_stream().map(|chunk| {
            chunk.map_err(|error| SandboxException::new(format!("stream error: {error}")))
        });
        Ok(Box::new(stream))
    }

    async fn write_files(&self, entries: Vec<WriteEntry>) -> Result<()> {
        for entry in &entries {
            entry
                .validate()
                .map_err(SandboxException::from)?;
        }
        let payload: Vec<serde_json::Value> = entries
            .iter()
            .map(|entry| {
                let content = match &entry.data {
                    Some(WriteData::Text(text)) => text.clone(),
                    Some(WriteData::Bytes(bytes)) => String::from_utf8_lossy(bytes).to_string(),
                    None => String::new(),
                };
                serde_json::json!({
                    "path": entry.path,
                    "content": content,
                    "encoding": entry.encoding,
                    "mode": entry.mode,
                    "owner": entry.owner,
                    "group": entry.group,
                })
            })
            .collect();
        self.post_json("/files/upload", serde_json::json!({ "entries": payload }))
            .await
            .map(|_| ())
    }

    async fn write_file(
        &self,
        path: &str,
        data: WriteFileData,
        mode: u32,
        owner: Option<&str>,
        group: Option<&str>,
    ) -> Result<()> {
        let entry = match data {
            WriteFileData::Text { content, encoding } => WriteEntry {
                path: path.to_string(),
                data: Some(WriteData::Text(content)),
                mode,
                owner: owner.map(str::to_string),
                group: group.map(str::to_string),
                encoding,
            },
            WriteFileData::Bytes(bytes) => WriteEntry {
                path: path.to_string(),
                data: Some(WriteData::Bytes(bytes.to_vec())),
                mode,
                owner: owner.map(str::to_string),
                group: group.map(str::to_string),
                encoding: "utf-8".to_string(),
            },
        };
        self.write_files(vec![entry]).await
    }

    async fn create_directories(&self, entries: Vec<WriteEntry>) -> Result<()> {
        let paths: Vec<&str> = entries.iter().map(|entry| entry.path.as_str()).collect();
        self.post_json("/files/mkdir", serde_json::json!({ "paths": paths }))
            .await
            .map(|_| ())
    }

    async fn delete_files(&self, paths: Vec<String>) -> Result<()> {
        self.post_json("/files/delete", serde_json::json!({ "paths": paths }))
            .await
            .map(|_| ())
    }

    async fn delete_directories(&self, paths: Vec<String>) -> Result<()> {
        self.post_json(
            "/files/delete",
            serde_json::json!({ "paths": paths, "recursive": true }),
        )
        .await
        .map(|_| ())
    }

    async fn move_files(&self, entries: Vec<MoveEntry>) -> Result<()> {
        for entry in &entries {
            entry.validate().map_err(SandboxException::from)?;
        }
        self.post_json("/files/move", serde_json::json!({ "entries": entries }))
            .await
            .map(|_| ())
    }

    async fn set_permissions(&self, entries: Vec<SetPermissionEntry>) -> Result<()> {
        for entry in &entries {
            entry.validate().map_err(SandboxException::from)?;
        }
        self.post_json(
            "/files/permissions",
            serde_json::json!({ "entries": entries }),
        )
        .await
        .map(|_| ())
    }

    async fn replace_contents(&self, entries: Vec<ContentReplaceEntry>) -> Result<()> {
        self.replace_contents_detailed(entries).await.map(|_| ())
    }

    async fn replace_contents_detailed(
        &self,
        entries: Vec<ContentReplaceEntry>,
    ) -> Result<Vec<ContentReplaceResult>> {
        for entry in &entries {
            entry.validate().map_err(SandboxException::from)?;
        }
        let value = self
            .post_json(
                "/files/replace",
                serde_json::json!({ "entries": entries }),
            )
            .await?;
        FilesystemModelConverter::parse_replace_results(
            value.get("results").unwrap_or(&value),
        )
    }

    async fn search(&self, entry: SearchEntry) -> Result<Vec<EntryInfo>> {
        entry.validate().map_err(SandboxException::from)?;
        let client = require_client(&self.config)?;
        let url = self.url(&format!(
            "/files/search?path={}&pattern={}",
            super::quote_path_segment(&entry.path),
            super::quote_path_segment(&entry.pattern)
        ));
        let response = send_request(
            &client,
            Method::GET,
            url,
            &self.config.retry_policy,
            self.headers(),
            None,
        )
        .await?;
        let response = ensure_success(response).await?;
        let value: serde_json::Value = parse_json(response).await?;
        FilesystemModelConverter::parse_entries(value.get("entries").unwrap_or(&value))
    }

    async fn list_directory(&self, entry: DirectoryListEntry) -> Result<Vec<EntryInfo>> {
        entry.validate().map_err(SandboxException::from)?;
        let client = require_client(&self.config)?;
        let mut url = self.url(&format!(
            "/files/list?path={}",
            super::quote_path_segment(&entry.path)
        ));
        if let Some(depth) = entry.depth {
            url.push_str(&format!("&depth={depth}"));
        }
        let response = send_request(
            &client,
            Method::GET,
            url,
            &self.config.retry_policy,
            self.headers(),
            None,
        )
        .await?;
        let response = ensure_success(response).await?;
        let value: serde_json::Value = parse_json(response).await?;
        FilesystemModelConverter::parse_entries(value.get("entries").unwrap_or(&value))
    }

    async fn get_file_info(&self, paths: Vec<String>) -> Result<HashMap<String, EntryInfo>> {
        let client = require_client(&self.config)?;
        let response = send_request(
            &client,
            Method::POST,
            self.url("/files/info"),
            &self.config.retry_policy,
            self.headers(),
            Some(serde_json::json!({ "paths": paths })),
        )
        .await?;
        let response = ensure_success(response).await?;
        let value: serde_json::Value = parse_json(response).await?;
        serde_json::from_value(value)
            .map_err(|error| SandboxException::new(format!("invalid file info: {error}")))
    }
}

/// Expose the header builder for the isolated wrapper.
pub(crate) fn filesystem_headers(headers: &HashMap<String, String>) -> reqwest::header::HeaderMap {
    build_headers(headers)
}

/// Unused import guard: keeps `read_text` available for diagnostics adapters.
#[allow(dead_code)]
fn _keep_read_text() -> fn(reqwest::Response) -> futures::future::BoxFuture<'static, Result<String>> {
    |response| Box::pin(async move { read_text(response).await })
}
