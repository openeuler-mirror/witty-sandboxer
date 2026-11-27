//! SDK client factory stored in the command context (`client.py`).

use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Duration;

use sandbox_sdk::config::ConnectionConfig;
use sandbox_sdk::exceptions::Result;
use sandbox_sdk::sync::manager::SandboxManagerSync;

use crate::config::ResolvedConfig;
use crate::output::OutputFormatter;

/// Shared context passed to every command (`ClientContext`).
pub struct ClientContext {
    pub resolved_config: ResolvedConfig,
    pub config_path: PathBuf,
    pub output: OutputFormatter,
    manager: Mutex<Option<SandboxManagerSync>>,
}

impl ClientContext {
    pub fn new(resolved_config: ResolvedConfig, config_path: PathBuf) -> Self {
        let color = resolved_config.color;
        Self {
            resolved_config,
            config_path,
            output: OutputFormatter::new("table", color),
            manager: OnceLock::new(),
        }
    }

    /// Build the SDK connection config from resolved CLI settings.
    pub fn connection_config(&self) -> ConnectionConfig {
        let cfg = &self.resolved_config;
        ConnectionConfig {
            api_key: cfg.api_key.clone(),
            domain: cfg.domain.clone(),
            protocol: cfg.protocol.clone(),
            request_timeout: Duration::from_secs(cfg.request_timeout.max(1) as u64),
            use_server_proxy: cfg.use_server_proxy,
            ..Default::default()
        }
    }

    /// Lazily create and cache a blocking manager (`get_manager`).
    pub fn manager(&self) -> Result<&SandboxManagerSync> {
        let mut slot = self
            .manager
            .lock()
            .expect("client context manager lock poisoned");
        if slot.is_none() {
            *slot = Some(SandboxManagerSync::new(Some(self.connection_config()))?);
        }
        Ok(slot.as_ref().expect("manager initialized"))
    }

    /// Normalize a user-supplied sandbox id (`resolve_sandbox_id`).
    pub fn resolve_sandbox_id(&self, sandbox_id: &str) -> String {
        sandbox_id.to_string()
    }

    /// Attach a command-scoped formatter (`make_output`).
    pub fn make_output(&mut self, fmt: &str) -> OutputFormatter {
        let formatter = OutputFormatter::new(fmt, self.resolved_config.color);
        self.output = formatter.clone();
        formatter
    }

    /// Release SDK resources (`close`).
    pub fn close(&self) {
        if let Ok(mut slot) = self.manager.lock() {
            if let Some(manager) = slot.as_ref() {
                let _ = manager.close();
            }
            *slot = None;
        }
    }
}
