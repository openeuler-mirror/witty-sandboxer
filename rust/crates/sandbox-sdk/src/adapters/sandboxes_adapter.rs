//! Port of `opensandbox/adapters/sandboxes_adapter.py`.
//!
//! Lifecycle control-plane adapter. The Python version wraps the generated
//! `opensandbox.api.lifecycle` client; the Rust port talks to the same HTTP
//! paths and deserializes into `crate::models` directly.

use std::collections::HashMap;
use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use reqwest::Method;
use tokio::sync::Mutex;

use crate::adapters::converter::response_handler::{ensure_success, parse_json};
use crate::adapters::endpoint_cache::{AsyncEndpointCache, EndpointKey};
use crate::adapters::{
    bearer_headers, encode_metadata_filter, quote_path_segment, require_client, send_request,
};
use crate::config::ConnectionConfig;
use crate::exceptions::{Result, SandboxException};
use crate::models::sandboxes::{
    CreateSnapshotRequest, NetworkPolicy, PagedSandboxInfos, PagedSnapshotInfos, SandboxCreateResponse,
    SandboxEndpoint, SandboxFilter, SandboxInfo, SandboxRenewResponse, SnapshotFilter,
    SnapshotInfo,
};
use crate::models::templates::{
    CreateTemplateRequest, PagedTemplateInfos, TemplateFilter, TemplateInfo,
};
use crate::services::sandbox::{CreateSandboxParams, Sandboxes};

pub struct SandboxesAdapter {
    config: ConnectionConfig,
    cache: Option<Mutex<AsyncEndpointCache>>,
}

impl SandboxesAdapter {
    pub fn new(config: ConnectionConfig) -> Self {
        let cache = if config.endpoint_cache_disabled {
            None
        } else {
            Some(Mutex::new(AsyncEndpointCache::new(
                config.endpoint_cache_size,
                config.endpoint_cache_ttl,
            )))
        };
        Self { config, cache }
    }

    fn url(&self, suffix: &str) -> String {
        format!("{}{}", self.config.get_base_url(), suffix)
    }

    async fn request(
        &self,
        method: Method,
        suffix: &str,
        body: Option<serde_json::Value>,
    ) -> Result<serde_json::Value> {
