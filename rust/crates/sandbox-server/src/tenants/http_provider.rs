//! HTTP-backed tenant provider (`tenants/http_provider.py`).
//!
//! Resolves API keys against a remote tenant service with a stale-while-error
//! cache. `lookup` is sync (called from the auth middleware); the HTTP call
//! uses `reqwest::blocking` off the async runtime.

use std::collections::HashMap;
use std::sync::RwLock;
use std::time::{Duration, Instant};

use serde::Deserialize;

use crate::tenants::models::TenantEntry;
use crate::tenants::provider::{ReloadCallback, TenantProvider, TenantProviderUnavailable};

/// Configuration for the HTTP tenant provider.
#[derive(Debug, Clone)]
pub struct HttpTenantProviderConfig {
    pub endpoint: String,
    pub max_stale_seconds: u64,
    pub timeout_seconds: u64,
    pub auth_header: Option<String>,
    pub auth_token: Option<String>,
}

impl Default for HttpTenantProviderConfig {
    fn default() -> Self {
        Self {
            endpoint: String::new(),
            max_stale_seconds: 60,
            timeout_seconds: 5,
            auth_header: None,
            auth_token: None,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
struct RemoteTenant {
    name: String,
