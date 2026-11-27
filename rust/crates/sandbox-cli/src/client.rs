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
