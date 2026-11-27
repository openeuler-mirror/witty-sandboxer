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
            body.insert("credentialProxy".into(), serde_json::json!(proxy));
        }
        if let Some(requests) = &params.resource_requests {
            body.insert("resourceRequests".into(), serde_json::json!(requests));
        }
        if let Some(lifecycle) = &params.lifecycle {
            body.insert("lifecycle".into(), serde_json::json!(lifecycle));
        }
        Ok(serde_json::Value::Object(body))
    }

    async fn fetch_endpoint(
        &self,
        sandbox_id: &str,
        port: u16,
        use_server_proxy: bool,
        expires: Option<i64>,
    ) -> Result<SandboxEndpoint> {
        let mut suffix = format!(
            "/sandboxes/{}/endpoints/{}?use_server_proxy={}",
            quote_path_segment(sandbox_id),
            port,
            use_server_proxy
        );
        if let Some(expires) = expires {
            suffix.push_str(&format!("&expires={expires}"));
        }
        let value = self.request(Method::GET, &suffix, None).await?;
        let mut endpoint: SandboxEndpoint = serde_json::from_value(value)
            .map_err(|error| SandboxException::new(format!("invalid endpoint: {error}")))?;
        if endpoint.origin.is_none() {
            endpoint.origin = Some(crate::models::sandboxes::SandboxOrigin::UNKNOWN.to_string());
        }
        Ok(endpoint)
    }
}

#[async_trait]
impl Sandboxes for SandboxesAdapter {
    async fn create_sandbox(&self, params: CreateSandboxParams) -> Result<SandboxCreateResponse> {
        let body = self.create_body(&params).await?;
        let value = self.request(Method::POST, "/sandboxes", Some(body)).await?;
        serde_json::from_value(value)
            .map_err(|error| SandboxException::new(format!("invalid create response: {error}")))
    }

    async fn create_sandbox_from_template(
        &self,
        template_id: &str,
        timeout: Duration,
        metadata: Option<HashMap<String, String>>,
        network_policy: Option<NetworkPolicy>,
        extensions: Option<HashMap<String, String>>,
    ) -> Result<SandboxCreateResponse> {
        let mut body = serde_json::Map::new();
        body.insert("templateId".into(), serde_json::json!(template_id));
        body.insert("timeout".into(), serde_json::json!(timeout.as_secs()));
        if let Some(metadata) = metadata {
            body.insert("metadata".into(), serde_json::json!(metadata));
        }
        if let Some(policy) = network_policy {
            body.insert("networkPolicy".into(), serde_json::json!(policy));
        }
        if let Some(extensions) = extensions {
            body.insert("extensions".into(), serde_json::json!(extensions));
        }
        let value = self
            .request(Method::POST, "/sandboxes", Some(serde_json::Value::Object(body)))
            .await?;
        serde_json::from_value(value)
            .map_err(|error| SandboxException::new(format!("invalid create response: {error}")))
    }

    async fn get_sandbox_info(&self, sandbox_id: &str) -> Result<SandboxInfo> {
        let value = self
            .request(
                Method::GET,
                &format!("/sandboxes/{}", quote_path_segment(sandbox_id)),
                None,
            )
            .await?;
        serde_json::from_value(value)
            .map_err(|error| SandboxException::new(format!("invalid sandbox info: {error}")))
    }

    async fn list_sandboxes(&self, filter: SandboxFilter) -> Result<PagedSandboxInfos> {
        let mut query: Vec<String> = Vec::new();
        if let Some(states) = &filter.states {
            query.push(format!("states={}", states.join(",")));
        }
        if let Some(metadata) = &filter.metadata {
            query.push(format!("metadata={}", encode_metadata_filter(metadata)));
        }
        if let Some(page_size) = filter.page_size {
            query.push(format!("pageSize={page_size}"));
        }
        if let Some(page) = filter.page {
            query.push(format!("page={page}"));
        }
        let suffix = if query.is_empty() {
            "/sandboxes".to_string()
        } else {
            format!("/sandboxes?{}", query.join("&"))
        };
        let value = self.request(Method::GET, &suffix, None).await?;
        serde_json::from_value(value)
            .map_err(|error| SandboxException::new(format!("invalid sandbox list: {error}")))
    }

    async fn patch_sandbox_metadata(
        &self,
        sandbox_id: &str,
        patch: HashMap<String, Option<String>>,
    ) -> Result<SandboxInfo> {
        let value = self
            .request(
                Method::PATCH,
                &format!("/sandboxes/{}/metadata", quote_path_segment(sandbox_id)),
                Some(serde_json::json!(patch)),
            )
            .await?;
        serde_json::from_value(value)
            .map_err(|error| SandboxException::new(format!("invalid sandbox info: {error}")))
    }

    async fn get_sandbox_endpoint(
        &self,
        sandbox_id: &str,
        port: u16,
        use_server_proxy: bool,
    ) -> Result<SandboxEndpoint> {
        let key: EndpointKey = (
            sandbox_id.to_string(),
            port,
            use_server_proxy,
            None,
        );
        match &self.cache {
            None => {
                self.fetch_endpoint(sandbox_id, port, use_server_proxy, None)
                    .await
            }
            Some(cache) => {
                // Cached endpoints are returned directly; misses are fetched
                // under the cache lock to avoid duplicate round-trips.
                let mut guard = cache.lock().await;
                if let Some(endpoint) = guard.get(&key) {
                    return Ok(endpoint);
                }
                drop(guard);
                let endpoint = self.fetch_endpoint(sandbox_id, port, use_server_proxy, None).await?;
                cache.lock().await.put(key, endpoint.clone());
                Ok(endpoint)
            }
        }
    }

    async fn get_signed_sandbox_endpoint(
        &self,
        sandbox_id: &str,
        port: u16,
        expires: i64,
        use_server_proxy: bool,
    ) -> Result<SandboxEndpoint> {
        // Signed endpoints are never cached: the token is caller-specific.
        self.fetch_endpoint(sandbox_id, port, use_server_proxy, Some(expires))
            .await
    }

    async fn pause_sandbox(&self, sandbox_id: &str) -> Result<()> {
        self.request(
            Method::POST,
            &format!("/sandboxes/{}/pause", quote_path_segment(sandbox_id)),
            None,
        )
        .await
        .map(|_| ())
    }

    async fn resume_sandbox(&self, sandbox_id: &str) -> Result<()> {
        self.request(
            Method::POST,
            &format!("/sandboxes/{}/resume", quote_path_segment(sandbox_id)),
            None,
        )
        .await
        .map(|_| ())
    }

    async fn renew_sandbox_expiration(
        &self,
        sandbox_id: &str,
        new_expiration_time: DateTime<Utc>,
    ) -> Result<SandboxRenewResponse> {
        let value = self
            .request(
                Method::POST,
                &format!(
                    "/sandboxes/{}/renew-expiration",
                    quote_path_segment(sandbox_id)
                ),
                Some(serde_json::json!({ "expiresAt": new_expiration_time })),
            )
            .await?;
        serde_json::from_value(value).map_err(|error| {
            SandboxException::new(format!("invalid renew response: {error}"))
        })
    }

    async fn kill_sandbox(&self, sandbox_id: &str) -> Result<()> {
        let result = self
            .request(
                Method::DELETE,
                &format!("/sandboxes/{}", quote_path_segment(sandbox_id)),
                None,
            )
            .await
            .map(|_| ());
        if result.is_ok() {
            self.invalidate_endpoint_cache(sandbox_id);
        }
        result
    }

    async fn create_snapshot(
        &self,
        sandbox_id: &str,
        request: Option<CreateSnapshotRequest>,
    ) -> Result<SnapshotInfo> {
        let body = serde_json::json!(request.unwrap_or_default());
        let value = self
            .request(
                Method::POST,
                &format!("/sandboxes/{}/snapshots", quote_path_segment(sandbox_id)),
                Some(body),
            )
            .await?;
        serde_json::from_value(value)
            .map_err(|error| SandboxException::new(format!("invalid snapshot: {error}")))
    }

    async fn get_snapshot(&self, snapshot_id: &str) -> Result<SnapshotInfo> {
        let value = self
            .request(
                Method::GET,
                &format!("/snapshots/{}", quote_path_segment(snapshot_id)),
                None,
            )
            .await?;
        serde_json::from_value(value)
            .map_err(|error| SandboxException::new(format!("invalid snapshot: {error}")))
    }

    async fn list_snapshots(&self, filter: SnapshotFilter) -> Result<PagedSnapshotInfos> {
        let mut query: Vec<String> = Vec::new();
        if let Some(sandbox_id) = &filter.sandbox_id {
            query.push(format!("sandboxId={}", quote_path_segment(sandbox_id)));
        }
        if let Some(name) = &filter.name {
            query.push(format!("name={}", quote_path_segment(name)));
        }
        if let Some(states) = &filter.states {
            query.push(format!("states={}", states.join(",")));
        }
        if let Some(page_size) = filter.page_size {
            query.push(format!("pageSize={page_size}"));
        }
        if let Some(page) = filter.page {
            query.push(format!("page={page}"));
        }
        let suffix = if query.is_empty() {
            "/snapshots".to_string()
        } else {
            format!("/snapshots?{}", query.join("&"))
        };
        let value = self.request(Method::GET, &suffix, None).await?;
        serde_json::from_value(value)
            .map_err(|error| SandboxException::new(format!("invalid snapshot list: {error}")))
    }

    async fn delete_snapshot(&self, snapshot_id: &str) -> Result<()> {
        self.request(
            Method::DELETE,
            &format!("/snapshots/{}", quote_path_segment(snapshot_id)),
            None,
        )
        .await
        .map(|_| ())
    }

    async fn create_template(&self, request: CreateTemplateRequest) -> Result<TemplateInfo> {
        let value = self
            .request(Method::POST, "/templates", Some(serde_json::json!(request)))
            .await?;
        serde_json::from_value(value)
            .map_err(|error| SandboxException::new(format!("invalid template: {error}")))
    }

    async fn get_template(&self, template_id: &str) -> Result<TemplateInfo> {
        let value = self
            .request(
                Method::GET,
                &format!("/templates/{}", quote_path_segment(template_id)),
                None,
            )
            .await?;
        serde_json::from_value(value)
            .map_err(|error| SandboxException::new(format!("invalid template: {error}")))
    }

    async fn list_templates(&self, filter: TemplateFilter) -> Result<PagedTemplateInfos> {
        let mut query: Vec<String> = Vec::new();
        if let Some(metadata) = &filter.metadata {
            query.push(format!("metadata={}", encode_metadata_filter(metadata)));
        }
        if let Some(page_size) = filter.page_size {
            query.push(format!("pageSize={page_size}"));
        }
        if let Some(page) = filter.page {
            query.push(format!("page={page}"));
        }
        let suffix = if query.is_empty() {
            "/templates".to_string()
        } else {
            format!("/templates?{}", query.join("&"))
        };
        let value = self.request(Method::GET, &suffix, None).await?;
        serde_json::from_value(value)
            .map_err(|error| SandboxException::new(format!("invalid template list: {error}")))
    }

    async fn delete_template(&self, template_id: &str) -> Result<()> {
        self.request(
            Method::DELETE,
            &format!("/templates/{}", quote_path_segment(template_id)),
            None,
        )
        .await
        .map(|_| ())
    }

    fn invalidate_endpoint_cache(&self, sandbox_id: &str) {
        if let Some(cache) = &self.cache {
            if let Ok(mut guard) = cache.try_lock() {
                guard.invalidate(sandbox_id);
            }
        }
    }
}
