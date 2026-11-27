//! Port of `opensandbox/adapters/command_adapter.py`.
//!
//! execd command plane: `POST /command` (streaming or background),
//! `DELETE /command/{id}`, `GET /command/{id}/status`, `GET /command/{id}/logs`,
//! plus bash sessions (`POST /session`, `POST /session/{id}/run`,
//! `DELETE /session/{id}`).

use std::collections::HashMap;
use std::time::Duration;

use async_trait::async_trait;
use futures::StreamExt;
use reqwest::Method;

use crate::adapters::converter::execution_converter::ExecutionConverter;
use crate::adapters::converter::execution_event_dispatcher::ExecutionEventDispatcher;
use crate::adapters::converter::response_handler::{ensure_success, parse_json};
use crate::adapters::sse::LegacyJsonSseNormalizer;
use crate::adapters::{require_client, send_request};
use crate::config::ConnectionConfig;
use crate::exceptions::{Result, SandboxException};
use crate::models::execd::{
    CommandLogs, CommandStatus, Execution, ExecutionHandlers, RunCommandOpts,
};
use crate::models::sandboxes::SandboxEndpoint;
use crate::services::command::{Command, Commands};

pub struct CommandsAdapter {
    config: ConnectionConfig,
    endpoint: SandboxEndpoint,
}

impl CommandsAdapter {
    pub fn new(config: ConnectionConfig, endpoint: SandboxEndpoint) -> Self {
        Self { config, endpoint }
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.endpoint.endpoint.trim_end_matches('/'), path)
    }

    fn headers(&self) -> HashMap<String, String> {
        self.endpoint.build_request_headers(&self.config)
    }

    fn payload(command: &Command, opts: Option<&RunCommandOpts>) -> serde_json::Value {
        let mut payload = serde_json::Map::new();
        match command {
            Command::Text(text) => {
                payload.insert("command".into(), serde_json::json!(text));
            }
            Command::Argv(argv) => {
                payload.insert("argv".into(), serde_json::json!(argv));
