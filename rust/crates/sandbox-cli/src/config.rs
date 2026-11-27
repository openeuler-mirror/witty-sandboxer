//! CLI configuration loading (`config.py`).
//!
//! Priority (highest to lowest): CLI flags → environment variables → config
//! file (`~/.opensandbox/config.toml`) → SDK defaults.

use std::path::{Path, PathBuf};

use serde::Deserialize;

pub const DEFAULT_CONFIG_TEMPLATE: &str = r#"# OpenSandbox CLI configuration
# Priority: CLI flags > environment variables > this file > SDK defaults

[connection]
# api_key = "your-api-key"
# domain = "localhost:8080"
# protocol = "http"
# request_timeout = 30
# use_server_proxy = false

[output]
# color = true

[defaults]
# image = "python:3.11"
# timeout = "10m"  # or "none" for manual cleanup mode
"#;

/// Default config directory (`DEFAULT_CONFIG_DIR`).
pub fn default_config_dir() -> PathBuf {
    home_dir().join(".opensandbox")
}

/// Default config path (`DEFAULT_CONFIG_PATH`).
pub fn default_config_path() -> PathBuf {
    default_config_dir().join("config.toml")
}

fn home_dir() -> PathBuf {
    std::env::var("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."))
}

#[derive(Debug, Clone, Default, Deserialize)]
struct ConnectionSection {
    #[serde(default)]
    api_key: Option<String>,
    #[serde(default)]
    domain: Option<String>,
    #[serde(default)]
    protocol: Option<String>,
    #[serde(default)]
    request_timeout: Option<i64>,
    #[serde(default)]
