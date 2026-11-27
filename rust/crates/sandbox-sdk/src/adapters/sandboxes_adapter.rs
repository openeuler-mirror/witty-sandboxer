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
        let client = require_client(&self.config)?;
        let response = send_request(
            &client,
            method,
            self.url(suffix),
            &self.config.retry_policy,
            bearer_headers(&self.config),
            body,
        )
        .await?;
        let response = ensure_success(response).await?;
        if response.status() == reqwest::StatusCode::NO_CONTENT {
            return Ok(serde_json::Value::Null);
        }
        parse_json(response).await
    }

    async fn create_body(&self, params: &CreateSandboxParams) -> Result<serde_json::Value> {
        if let Some(spec) = &params.spec {
            spec.validate().map_err(SandboxException::from)?;
        }
        if let Some(lifecycle) = &params.lifecycle {
            lifecycle.validate().map_err(SandboxException::from)?;
        }
        if let Some(volumes) = &params.volumes {
            for volume in volumes {
                volume.validate().map_err(SandboxException::from)?;
            }
        }
        let mut body = serde_json::Map::new();
        if let Some(spec) = &params.spec {
            body.insert("image".into(), serde_json::json!(spec));
        }
        if let Some(entrypoint) = &params.entrypoint {
            body.insert("entrypoint".into(), serde_json::json!(entrypoint));
        }
        body.insert("env".into(), serde_json::json!(params.env));
        body.insert("metadata".into(), serde_json::json!(params.metadata));
        if let Some(timeout) = params.timeout {
            body.insert("timeout".into(), serde_json::json!(timeout.as_secs()));
        }
        body.insert("resource".into(), serde_json::json!(params.resource));
        if let Some(policy) = &params.network_policy {
            body.insert("networkPolicy".into(), serde_json::json!(policy));
        }
        body.insert("extensions".into(), serde_json::json!(params.extensions));
        if let Some(volumes) = &params.volumes {
            body.insert("volumes".into(), serde_json::json!(volumes));
        }
        if let Some(platform) = &params.platform {
            body.insert("platform".into(), serde_json::json!(platform));
        }
        if params.secure_access {
            body.insert("secureAccess".into(), serde_json::json!(true));
        }
        if let Some(snapshot_id) = &params.snapshot_id {
            body.insert("snapshotId".into(), serde_json::json!(snapshot_id));
        }
        if let Some(proxy) = &params.credential_proxy {
