//! Adapters mapping SDK services onto the lifecycle/execd HTTP APIs
//! (`opensandbox/adapters/`).
//!
//! Python adapts the generated OpenAPI client (`opensandbox.api.*`). The Rust
//! rewrite intentionally skips the generated layer and deserializes API DTOs
//! straight into the `models` structs with `serde`; the HTTP surface and error
//! mapping remain identical to the Python adapters.

pub mod command_adapter;
pub mod converter;
pub mod diagnostics_adapter;
pub mod egress_adapter;
pub mod endpoint_cache;
pub mod factory;
pub mod filesystem_adapter;
pub mod health_adapter;
pub mod isolated_adapter;
pub mod isolated_filesystem_adapter;
pub mod metrics_adapter;
pub mod network_policy_adapter;
pub mod sandboxes_adapter;
pub mod sse;

pub use endpoint_cache::AsyncEndpointCache;
pub use factory::AdapterFactory;

use std::collections::HashMap;

use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use reqwest::Method;

use crate::exceptions::{Result, SandboxException};
use crate::transport::async_retry::{execute, Attempt};
use crate::transport::classify::{classify_transport_exception, outcome_for_status};
use crate::transport::retry::RetryPolicy;

/// Build a `reqwest::HeaderMap` from string headers (invalid pairs are skipped).
pub(crate) fn build_headers(headers: &HashMap<String, String>) -> HeaderMap {
    let mut map = HeaderMap::new();
    for (key, value) in headers {
        if let (Ok(name), Ok(value)) = (
            HeaderName::from_bytes(key.as_bytes()),
            HeaderValue::from_str(value),
        ) {
            map.insert(name, value);
        }
    }
    map
}

/// Send one request through the retry executor.
///
/// Mirrors the Python `RetryTransport` behaviour: each attempt is classified,
/// retries are decided by `RetryPolicy`, and non-2xx responses are returned to
/// the caller for API-level error mapping.
pub(crate) async fn send_request(
    client: &reqwest::Client,
    method: Method,
    url: String,
    policy: &RetryPolicy,
    headers: HashMap<String, String>,
    body: Option<serde_json::Value>,
) -> Result<reqwest::Response> {
    let method_name = method.as_str().to_string();
    let replayable = true;
    let client = client.clone();

    execute(&method_name, &url, policy, replayable, || {
        let client = client.clone();
        let url = url.clone();
        let headers = headers.clone();
        let body = body.clone();
        let method = method.clone();
        async move {
            let mut request = client.request(method, url).headers(build_headers(&headers));
            if let Some(payload) = body {
                request = request.json(&payload);
            }
            match request.send().await {
                Ok(response) => {
                    let outcome = outcome_for_status(response.status().as_u16());
                    Attempt::Done {
                        outcome,
                        value: Some(response),
                    }
                }
                Err(error) => Attempt::Transport {
                    outcome: classify_transport_exception(&error),
                    error,
                },
            }
        }
    })
    .await
}

/// Percent-encode one path segment (Python `urllib.parse.quote`).
pub(crate) fn quote_path_segment(value: &str) -> String {
    url::form_urlencoded::byte_serialize(value.as_bytes()).collect()
}

/// Encode a metadata filter for the `metadata` query parameter.
///
/// Keys and values are individually percent-encoded and joined with `&`, so
/// values containing `&`, `=` or `%` round-trip through the server.
pub fn encode_metadata_filter(metadata: &HashMap<String, String>) -> String {
    metadata
        .iter()
        .map(|(key, value)| {
            format!(
                "{}={}",
                quote_path_segment(key),
                quote_path_segment(value)
            )
        })
        .collect::<Vec<_>>()
        .join("&")
}

/// Build the `Authorization` header pair used by the lifecycle API.
pub(crate) fn bearer_headers(config: &crate::config::ConnectionConfig) -> HashMap<String, String> {
    let mut headers = config.headers.clone();
    let api_key = config.get_api_key();
    if !api_key.is_empty() {
        headers.insert("Authorization".to_string(), format!("Bearer {api_key}"));
    }
    headers
}

/// Helper for endpoints that must never build an empty request.
pub(crate) fn require_client(
    config: &crate::config::ConnectionConfig,
) -> Result<reqwest::Client> {
    config
        .http_client()
        .cloned()
        .ok_or_else(|| SandboxException::new("connection transport is not initialized"))
}
