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
            }
        }
        if let Some(opts) = opts {
            payload.insert("background".into(), serde_json::json!(opts.background));
            if let Some(dir) = &opts.working_directory {
                payload.insert("workingDirectory".into(), serde_json::json!(dir));
            }
            if let Some(timeout) = opts.timeout {
                payload.insert("timeout".into(), serde_json::json!(timeout.as_secs()));
            }
            if let Some(uid) = opts.uid {
                payload.insert("uid".into(), serde_json::json!(uid));
            }
            if let Some(gid) = opts.gid {
                payload.insert("gid".into(), serde_json::json!(gid));
            }
            if let Some(envs) = &opts.envs {
                payload.insert("envs".into(), serde_json::json!(envs));
            }
        }
        serde_json::Value::Object(payload)
    }

    async fn consume_stream(
        &self,
        response: reqwest::Response,
        handlers: Option<ExecutionHandlers>,
    ) -> Result<Execution> {
        let mut dispatcher =
            ExecutionEventDispatcher::new(ExecutionConverter::new_execution(), handlers);
        let mut normalizer = LegacyJsonSseNormalizer::new();
        let mut buffer = String::new();
        let mut stream = response.bytes_stream();
        while let Some(chunk) = stream.next().await {
            let chunk = chunk
                .map_err(|error| SandboxException::new(format!("stream error: {error}")))?;
            let text = normalizer.feed(&String::from_utf8_lossy(&chunk));
            buffer.push_str(&text);
            for event in crate::adapters::sse::drain_events(&mut buffer) {
                let node = ExecutionConverter::parse_event_node(&event.data)?;
                dispatcher.dispatch(node).await;
            }
        }
        buffer.push_str(&normalizer.finish());
        for event in crate::adapters::sse::drain_events(&mut buffer) {
            let node = ExecutionConverter::parse_event_node(&event.data)?;
            dispatcher.dispatch(node).await;
        }
        Ok(dispatcher.execution)
    }
}

#[async_trait]
