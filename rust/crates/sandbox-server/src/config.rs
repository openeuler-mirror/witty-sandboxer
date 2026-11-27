//! TOML config model, defaults, and validation (`config.py`).
//!
//! The Python module uses pydantic for field validation. The Rust port uses
//! serde for deserialization plus explicit `validate`/`normalize` methods.
//! Defaults intentionally mirror the Python `Field(default=...)` values.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

pub const CONFIG_ENV_VAR: &str = "SANDBOX_CONFIG_PATH";
pub const API_KEY_ENV_VAR: &str = "OPENSANDBOX_SERVER_API_KEY";
pub const POSTGRESQL_DSN_ENV_VAR: &str = "OPENSANDBOX_STORE_POSTGRESQL_DSN";
pub const SECURE_ACCESS_KEYS_ENV_VAR: &str = "OPENSANDBOX_SECURE_ACCESS_KEYS";
pub const SECURE_ACCESS_ACTIVE_KEY_ENV_VAR: &str = "OPENSANDBOX_SECURE_ACCESS_ACTIVE_KEY";

pub const INGRESS_MODE_DIRECT: &str = "direct";
pub const INGRESS_MODE_GATEWAY: &str = "gateway";
pub const GATEWAY_ROUTE_MODE_WILDCARD: &str = "wildcard";
pub const GATEWAY_ROUTE_MODE_HEADER: &str = "header";
pub const GATEWAY_ROUTE_MODE_URI: &str = "uri";
pub const EGRESS_MODE_DNS: &str = "dns";
pub const EGRESS_MODE_DNS_NFT: &str = "dns+nft";

fn default_host() -> String {
    "0.0.0.0".into()
}
fn default_port() -> u16 {
    8080
}
fn default_runtime_type() -> String {
    "docker".into()
}
fn default_true() -> bool {
    true
}

/// Logging configuration (`LogConfig`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LogConfig {
    #[serde(default)]
    pub level: Option<String>,
    #[serde(default)]
    pub file_path: Option<String>,
    #[serde(default)]
    pub access_file_path: Option<String>,
    #[serde(default)]
    pub max_bytes: Option<u64>,
    #[serde(default)]
    pub backup_count: Option<u32>,
}

impl LogConfig {
    pub fn resolved_file_path(&self) -> Option<String> {
        self.file_path.as_ref().filter(|p| !p.trim().is_empty()).cloned()
    }
    pub fn resolved_access_file_path(&self) -> Option<String> {
        self.access_file_path
            .as_ref()
            .filter(|p| !p.trim().is_empty())
            .cloned()
    }
}

/// `[server]` section.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    #[serde(default = "default_host")]
    pub host: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default)]
    pub api_key: Option<String>,
    #[serde(default)]
    pub eip: Option<String>,
    #[serde(default)]
    pub max_sandbox_timeout_seconds: Option<u64>,
    #[serde(default)]
    pub thread_pool_size: Option<usize>,
    #[serde(default)]
    pub timeout_keep_alive: Option<u64>,
    #[serde(default)]
    pub timeout_graceful_shutdown: Option<u64>,
    #[serde(default)]
    pub loop_: Option<String>,
    #[serde(default)]
    pub http: Option<String>,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: default_host(),
            port: default_port(),
            api_key: None,
            eip: None,
            max_sandbox_timeout_seconds: None,
            thread_pool_size: None,
            timeout_keep_alive: None,
            timeout_graceful_shutdown: None,
            loop_: None,
            http: None,
        }
    }
}

/// `[runtime]` section.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeConfig {
    #[serde(rename = "type", default = "default_runtime_type")]
    pub runtime_type: String,
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            runtime_type: default_runtime_type(),
        }
    }
}

/// `[docker]` section.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DockerConfig {
    #[serde(default)]
    pub network_mode: Option<String>,
    #[serde(default)]
    pub publish_host: Option<String>,
    #[serde(default)]
    pub execd_port_start: Option<u16>,
    #[serde(default)]
    pub execd_port_end: Option<u16>,
    #[serde(default)]
    pub image: Option<String>,
    #[serde(default)]
    pub host_path_allowlist: Vec<String>,
}

/// `[kubernetes]` section.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KubernetesRuntimeConfig {
    #[serde(default)]
    pub namespace: Option<String>,
    #[serde(default)]
    pub kubeconfig: Option<String>,
    #[serde(default)]
    pub in_cluster: Option<bool>,
    #[serde(default)]
    pub workload_provider: Option<String>,
    #[serde(default)]
    pub ingress_mode: Option<String>,
}

/// `[tenants]` section.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TenantsConfig {
    #[serde(default)]
    pub provider: Option<String>,
    #[serde(default)]
    pub endpoint: Option<String>,
    #[serde(default)]
    pub max_stale_seconds: Option<u64>,
    #[serde(default)]
    pub timeout_seconds: Option<u64>,
    #[serde(default)]
    pub auth_header: Option<String>,
    #[serde(default)]
    pub auth_token: Option<String>,
    #[serde(default)]
    pub config_file: Option<String>,
}

impl TenantsConfig {
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.provider.as_deref() == Some("http") {
            let endpoint = self.endpoint.as_deref().unwrap_or("");
            if endpoint.trim().is_empty() {
                return Err(ConfigError::Invalid(
                    "tenants.endpoint is required when provider=\\"http\\"".into(),
                ));
            }
        }
        Ok(())
    }
}

/// `[store]` section.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StoreConfig {
    #[serde(default)]
    pub backend: Option<String>,
    #[serde(default)]
    pub postgresql_dsn: Option<String>,
    #[serde(default)]
    pub pool_size: Option<u32>,
}

impl StoreConfig {
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.backend.as_deref() == Some("postgresql")
            && self.postgresql_dsn.as_deref().unwrap_or("").trim().is_empty()
        {
            return Err(ConfigError::Invalid(
                "store.postgresql_dsn is required when backend=postgresql".into(),
            ));
        }
        Ok(())
    }
}

/// `[secure_access]` section (keyed HMAC signing).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SecureAccessConfig {
    #[serde(default)]
    pub active_key: Option<String>,
    #[serde(default)]
    pub keys: Vec<SecureAccessKey>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SecureAccessKey {
    #[serde(default)]
    pub key_id: Option<String>,
    #[serde(default)]
    pub key: Option<String>,
}

/// `[egress]` section.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EgressConfig {
    #[serde(default)]
    pub mode: Option<String>,
    #[serde(default)]
    pub otlp_endpoint: Option<String>,
}

/// Top-level application configuration (`AppConfig`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub server: ServerConfig,
    #[serde(default)]
    pub runtime: RuntimeConfig,
    #[serde(default)]
    pub docker: DockerConfig,
    #[serde(default)]
    pub kubernetes: Option<KubernetesRuntimeConfig>,
    #[serde(default)]
    pub tenants: Option<TenantsConfig>,
    #[serde(default)]
    pub store: StoreConfig,
    #[serde(default)]
    pub log: LogConfig,
    #[serde(default)]
    pub egress: EgressConfig,
    #[serde(default)]
    pub secure_access: SecureAccessConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            server: ServerConfig::default(),
            runtime: RuntimeConfig::default(),
            docker: DockerConfig::default(),
            kubernetes: None,
            tenants: None,
            store: StoreConfig::default(),
            log: LogConfig::default(),
            egress: EgressConfig::default(),
