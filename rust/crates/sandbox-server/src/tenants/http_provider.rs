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
    namespace: String,
}

#[derive(Debug, Clone)]
struct CacheEntry {
    tenant: Option<TenantEntry>,
    fetched_at: Instant,
}

/// Tenant provider backed by a remote HTTP endpoint.
pub struct HttpTenantProvider {
    config: HttpTenantProviderConfig,
    client: reqwest::blocking::Client,
    cache: RwLock<HashMap<String, CacheEntry>>,
    reload: RwLock<Option<ReloadCallback>>,
}

impl HttpTenantProvider {
    pub fn new(config: HttpTenantProviderConfig) -> Self {
        let client = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(config.timeout_seconds))
            .build()
            .unwrap_or_else(|_| reqwest::blocking::Client::new());
        Self {
            config,
            client,
            cache: RwLock::new(HashMap::new()),
            reload: RwLock::new(None),
        }
    }

    fn fetch(&self, api_key: &str) -> Result<Option<TenantEntry>, TenantProviderUnavailable> {
        let mut req = self.client.get(&self.config.endpoint);
        if let (Some(header), Some(token)) = (&self.config.auth_header, &self.config.auth_token) {
            req = req.header(header.as_str(), token.as_str());
        }
        req = req.header("OPEN-SANDBOX-API-KEY", api_key);

        let response = req.send().map_err(|e| {
            TenantProviderUnavailable(format!("tenant endpoint request failed: {e}"))
        })?;
        if response.status().as_u16() == 404 {
            return Ok(None);
        }
        if !response.status().is_success() {
            return Err(TenantProviderUnavailable(format!(
                "tenant endpoint returned status {}",
                response.status()
            )));
        }
        let remote: Option<RemoteTenant> = response.json().map_err(|e| {
            TenantProviderUnavailable(format!("tenant endpoint returned invalid body: {e}"))
        })?;
        Ok(remote.map(|r| TenantEntry::new(r.name, r.namespace, vec![api_key.to_string()])))
    }
}

impl TenantProvider for HttpTenantProvider {
    fn lookup(&self, api_key: &str) -> Result<Option<TenantEntry>, TenantProviderUnavailable> {
        if let Ok(cache) = self.cache.read() {
            if let Some(entry) = cache.get(api_key) {
                if entry.fetched_at.elapsed() < Duration::from_secs(self.config.max_stale_seconds) {
                    return Ok(entry.tenant.clone());
                }
            }
        }

        match self.fetch(api_key) {
            Ok(tenant) => {
                if let Ok(mut cache) = self.cache.write() {
                    cache.insert(
                        api_key.to_string(),
                        CacheEntry {
                            tenant: tenant.clone(),
                            fetched_at: Instant::now(),
                        },
                    );
                }
                Ok(tenant)
            }
            Err(err) => {
                // Serve stale data when the remote is unavailable.
                if let Ok(cache) = self.cache.read() {
                    if let Some(entry) = cache.get(api_key) {
                        return Ok(entry.tenant.clone());
                    }
                }
                Err(err)
            }
        }
    }

    fn list_tenants(&self) -> Vec<TenantEntry> {
        self.cache
            .read()
            .map(|cache| {
                cache
                    .values()
                    .filter_map(|e| e.tenant.clone())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    }

    fn supports_enumeration(&self) -> bool {
        // Per-key HTTP providers only know tenants discovered via lookups.
        false
    }

    fn ready(&self) -> bool {
        !self.config.endpoint.trim().is_empty()
    }

    fn on_reload(&self, callback: ReloadCallback) {
        if let Ok(mut slot) = self.reload.write() {
            *slot = Some(callback);
        }
    }
}
