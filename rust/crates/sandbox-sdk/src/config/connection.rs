//! Connection configuration for OpenSandbox operations (`config/connection.py`).

use std::collections::HashMap;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::config::client_ip;
use crate::exceptions::{InvalidArgumentException, Result};
use crate::transport::retry::RetryPolicy;

const ENV_API_KEY: &str = "OPEN_SANDBOX_API_KEY";
const ENV_DOMAIN: &str = "OPEN_SANDBOX_DOMAIN";
const DEFAULT_DOMAIN: &str = "localhost:8080";
const API_VERSION: &str = "v1";

fn default_protocol() -> String {
    "http".into()
}
fn default_request_timeout() -> Duration {
    Duration::from_secs(30)
}
fn default_user_agent() -> String {
    "OpenSandbox-Python-SDK/1.1.0".into()
}
fn default_endpoint_cache_ttl() -> Duration {
    Duration::from_secs(600)
}
fn default_endpoint_cache_size() -> usize {
    1024
}

/// Transport lifecycle: when `client` is created by the SDK it is "owned" and
/// closed on `close_transport_if_owned`; a caller-supplied client is not.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionConfig {
    pub api_key: Option<String>,
    pub domain: Option<String>,
    #[serde(default = "default_protocol")]
    pub protocol: String,
    #[serde(default = "default_request_timeout", with = "duration_secs")]
    pub request_timeout: Duration,
    #[serde(default)]
    pub debug: bool,
    #[serde(default = "default_user_agent")]
    pub user_agent: String,
    #[serde(default)]
    pub headers: HashMap<String, String>,
    #[serde(default)]
    pub retry_policy: RetryPolicy,
    #[serde(default)]
    pub use_server_proxy: bool,
    #[serde(default = "default_endpoint_cache_ttl", with = "duration_secs")]
    pub endpoint_cache_ttl: Duration,
    #[serde(default = "default_endpoint_cache_size")]
    pub endpoint_cache_size: usize,
    #[serde(default)]
    pub endpoint_cache_disabled: bool,
    #[serde(default)]
    pub disable_metrics: bool,
    #[serde(default)]
    pub enable_tracing: bool,
    /// True when the SDK built the shared HTTP client.
    #[serde(skip)]
    pub owns_transport: bool,
    /// Shared HTTP client (the Rust equivalent of `httpx.AsyncBaseTransport`).
    #[serde(skip)]
    pub client: Option<reqwest::Client>,
}

mod duration_secs {
    use std::time::Duration;

    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(d: &Duration, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_f64(d.as_secs_f64())
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Duration, D::Error> {
        let secs = f64::deserialize(d)?;
        Ok(Duration::from_secs_f64(secs.max(0.0)))
    }
}

impl Default for ConnectionConfig {
    fn default() -> Self {
        let mut headers = HashMap::new();
        client_ip::apply_client_ip(&mut headers);
        Self {
            api_key: None,
            domain: None,
            protocol: default_protocol(),
            request_timeout: default_request_timeout(),
            debug: false,
            user_agent: default_user_agent(),
            headers,
            retry_policy: RetryPolicy::default(),
            use_server_proxy: false,
            endpoint_cache_ttl: default_endpoint_cache_ttl(),
            endpoint_cache_size: default_endpoint_cache_size(),
            endpoint_cache_disabled: false,
            disable_metrics: false,
            enable_tracing: false,
            owns_transport: false,
            client: None,
        }
    }
}

impl ConnectionConfig {
    /// Validate and normalize protocol/timeout, mirroring pydantic validators.
    pub fn validate(&mut self) -> Result<()> {
        self.protocol = self.protocol.to_lowercase();
        if self.protocol != "http" && self.protocol != "https" {
            return Err(InvalidArgumentException::new(
                "Protocol must be 'http' or 'https'",
            )
            .into());
        }
        if self.request_timeout.is_zero() {
            return Err(InvalidArgumentException::new("Request timeout must be positive").into());
        }
        Ok(())
    }

    /// Ensure a shared HTTP client exists for this SDK resource.
    pub fn with_transport_if_missing(mut self) -> Result<Self> {
        if self.client.is_some() {
            return Ok(self);
        }
        let client = reqwest::Client::builder()
            .timeout(self.request_timeout)
            .pool_max_idle_per_host(20)
            .build()
            .map_err(|e| crate::exceptions::SandboxInternalException::new(format!(
                "failed to build HTTP client: {e}"
            )))?;
        self.client = Some(client);
        self.owns_transport = true;
        Ok(self)
    }

    /// Close the transport only if it was created by the SDK.
    pub async fn close_transport_if_owned(&mut self) -> Result<()> {
        if self.client.is_none() || !self.owns_transport {
            return Ok(());
        }
        self.client = None;
        self.owns_transport = false;
        Ok(())
    }

    pub fn get_api_key(&self) -> String {
        if let Some(key) = &self.api_key {
            if !key.is_empty() {
                return key.clone();
            }
        }
        std::env::var(ENV_API_KEY).unwrap_or_default()
    }

    pub fn get_domain(&self) -> String {
        if let Some(domain) = &self.domain {
            if !domain.is_empty() {
                return domain.clone();
            }
        }
        std::env::var(ENV_DOMAIN).unwrap_or_else(|_| DEFAULT_DOMAIN.to_string())
    }

    pub fn get_base_url(&self) -> String {
        let domain = self.get_domain();
        if domain.starts_with("http://") || domain.starts_with("https://") {
            format!("{domain}/{API_VERSION}")
        } else {
            format!("{}://{domain}/{API_VERSION}", self.protocol)
        }
    }

    /// Shared HTTP client, if any.
    pub fn http_client(&self) -> Option<&reqwest::Client> {
        self.client.as_ref()
    }
}
