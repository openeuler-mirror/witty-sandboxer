//! Synchronous connection configuration (`config/connection_sync.py`).
//!
//! Rust has no blocking/async transport split; this type reuses
//! [`ConnectionConfig`] and exposes blocking client construction for the
//! `sync` module facade.

use std::collections::HashMap;
use std::time::Duration;

use crate::config::connection::ConnectionConfig;
use crate::exceptions::Result;

pub const ENV_API_KEY: &str = "OPEN_SANDBOX_API_KEY";
pub const ENV_DOMAIN: &str = "OPEN_SANDBOX_DOMAIN";
pub const DEFAULT_DOMAIN: &str = "localhost:8080";
pub const API_VERSION: &str = "v1";

#[derive(Debug, Clone)]
pub struct ConnectionConfigSync {
    pub inner: ConnectionConfig,
    pub client: Option<reqwest::blocking::Client>,
    pub owns_transport: bool,
}

impl Default for ConnectionConfigSync {
    fn default() -> Self {
        Self {
            inner: ConnectionConfig::default(),
            client: None,
            owns_transport: false,
        }
    }
}

impl ConnectionConfigSync {
    pub fn from_async(inner: ConnectionConfig) -> Self {
        Self {
            inner,
            client: None,
            owns_transport: false,
        }
    }

    pub fn with_transport_if_missing(mut self) -> Result<Self> {
        if self.client.is_some() {
            return Ok(self);
        }
        let client = reqwest::blocking::Client::builder()
            .timeout(self.inner.request_timeout.max(Duration::from_secs(1)))
            .build()
            .map_err(|e| {
                crate::exceptions::SandboxInternalException::new(format!(
                    "failed to build blocking HTTP client: {e}"
                ))
            })?;
        self.client = Some(client);
        self.owns_transport = true;
        Ok(self)
    }

    pub fn close_transport_if_owned(&mut self) {
        if self.owns_transport {
            self.client = None;
            self.owns_transport = false;
        }
    }

    pub fn get_api_key(&self) -> String {
        self.inner.get_api_key()
    }

    pub fn get_domain(&self) -> String {
        self.inner.get_domain()
    }

    pub fn get_base_url(&self) -> String {
        self.inner.get_base_url()
    }

    pub fn headers(&self) -> HashMap<String, String> {
        self.inner.headers.clone()
    }

    pub fn user_agent(&self) -> &str {
        &self.inner.user_agent
    }

    pub fn use_server_proxy(&self) -> bool {
        self.inner.use_server_proxy
    }
}
