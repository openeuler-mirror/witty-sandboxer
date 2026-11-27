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
