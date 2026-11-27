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
