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
pub struct ResolvedConfig {
    pub api_key: Option<String>,
    pub domain: Option<String>,
    pub protocol: String,
    pub request_timeout: i64,
    pub use_server_proxy: bool,
    pub color: bool,
    pub default_image: Option<String>,
    pub default_timeout: Option<String>,
}

impl Default for ResolvedConfig {
    fn default() -> Self {
        Self {
            api_key: None,
            domain: None,
            protocol: "http".into(),
            request_timeout: 30,
            use_server_proxy: false,
            color: true,
            default_image: None,
            default_timeout: None,
        }
    }
}

fn env_non_empty(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

fn int_or_none(value: Option<String>) -> Option<i64> {
    value.and_then(|v| v.trim().parse::<i64>().ok())
}

fn bool_or_none(value: Option<String>) -> Option<bool> {
    match value?.trim().to_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Some(true),
        "0" | "false" | "no" | "off" => Some(false),
        _ => None,
    }
}

/// Merge config sources into a flat [`ResolvedConfig`] (`resolve_config`).
pub fn resolve_config(cli: &CliOverrides) -> ResolvedConfig {
    let file_cfg = load_config_file(cli.config_path.as_deref());
    let conn = &file_cfg.connection;

    let api_key = cli
        .api_key
        .clone()
        .or_else(|| env_non_empty("OPEN_SANDBOX_API_KEY"))
        .or_else(|| conn.api_key.clone());
    let domain = cli
        .domain
        .clone()
        .or_else(|| env_non_empty("OPEN_SANDBOX_DOMAIN"))
        .or_else(|| conn.domain.clone());
    let protocol = cli
        .protocol
        .clone()
        .or_else(|| env_non_empty("OPEN_SANDBOX_PROTOCOL"))
        .or_else(|| conn.protocol.clone())
        .unwrap_or_else(|| "http".into());
    let request_timeout = cli
        .request_timeout
        .or_else(|| int_or_none(env_non_empty("OPEN_SANDBOX_REQUEST_TIMEOUT")))
        .or(conn.request_timeout)
        .unwrap_or(30);
    let use_server_proxy = cli
        .use_server_proxy
        .or_else(|| bool_or_none(env_non_empty("OPEN_SANDBOX_USE_SERVER_PROXY")))
        .or(conn.use_server_proxy)
        .unwrap_or(false);

    ResolvedConfig {
        api_key,
        domain,
        protocol,
        request_timeout,
        use_server_proxy,
        color: file_cfg.output.color.unwrap_or(true),
        default_image: file_cfg.defaults.image.clone(),
        default_timeout: file_cfg.defaults.timeout.clone(),
    }
}

/// Unused import guard for callers that deserialize extra sections.
pub type ExtraSections = HashMap<String, String>;

/// Create a default config file (`init_config_file`).
pub fn init_config_file(config_path: Option<&Path>, force: bool) -> Result<PathBuf, String> {
    let path = config_path
        .map(Path::to_path_buf)
        .unwrap_or_else(default_config_path);
    if path.exists() && !force {
        return Err(format!(
            "Config file already exists at {}. Use --force to overwrite.",
            path.display()
        ));
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(&path, DEFAULT_CONFIG_TEMPLATE).map_err(|e| e.to_string())?;
    Ok(path)
}
