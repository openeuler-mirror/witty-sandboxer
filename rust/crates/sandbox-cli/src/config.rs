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
    use_server_proxy: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct OutputSection {
    #[serde(default)]
    color: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct DefaultsSection {
    #[serde(default)]
    image: Option<String>,
    #[serde(default)]
    timeout: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct FileConfig {
    #[serde(default)]
    connection: ConnectionSection,
    #[serde(default)]
    output: OutputSection,
    #[serde(default)]
    defaults: DefaultsSection,
}

/// Load and parse the TOML config file (empty when missing or malformed).
pub fn load_config_file(config_path: Option<&Path>) -> FileConfig {
    let path = config_path
        .map(Path::to_path_buf)
        .unwrap_or_else(default_config_path);
    if !path.exists() {
        return FileConfig::default();
    }
    match std::fs::read_to_string(&path) {
        Ok(raw) => toml::from_str(&raw).unwrap_or_default(),
        Err(_) => FileConfig::default(),
    }
}

/// CLI flag values forwarded into [`resolve_config`].
#[derive(Debug, Clone, Default)]
pub struct CliOverrides {
    pub api_key: Option<String>,
    pub domain: Option<String>,
    pub protocol: Option<String>,
    pub request_timeout: Option<i64>,
    pub use_server_proxy: Option<bool>,
    pub config_path: Option<PathBuf>,
}

/// Flat, resolved configuration shared by every command.
#[derive(Debug, Clone)]
