//! Execution-related data models (`models/execd.py`).

use std::collections::HashMap;
use std::time::Duration;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutputMessage {
    pub text: String,
    pub timestamp: i64,
    #[serde(default)]
    pub is_error: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionResult {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default)]
    pub timestamp: i64,
    #[serde(default)]
    pub extra_properties: HashMap<String, String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionError {
    pub name: String,
    pub value: String,
    #[serde(default)]
    pub timestamp: i64,
    #[serde(default)]
    pub traceback: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionLogs {
    #[serde(default)]
    pub stdout: Vec<OutputMessage>,
    #[serde(default)]
    pub stderr: Vec<OutputMessage>,
}

impl ExecutionLogs {
    pub fn add_stdout(&mut self, message: OutputMessage) {
        self.stdout.push(message);
    }

    pub fn add_stderr(&mut self, message: OutputMessage) {
        self.stderr.push(message);
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionComplete {
    pub timestamp: i64,
    pub execution_time_in_millis: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionInit {
    pub id: String,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Execution {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub execution_count: Option<i64>,
    #[serde(default)]
    pub result: Vec<ExecutionResult>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<ExecutionError>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub complete: Option<ExecutionComplete>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit_code: Option<i32>,
    #[serde(default)]
    pub logs: ExecutionLogs,
}

impl Execution {
    pub fn add_result(&mut self, result: ExecutionResult) {
        self.result.push(result);
    }

    /// Combined stdout and result text, trailing newlines stripped per chunk.
    pub fn text(&self) -> String {
        let mut chunks: Vec<String> = Vec::new();
        for msg in &self.logs.stdout {
            chunks.push(msg.text.trim_end_matches('\n').to_string());
        }
        for res in &self.result {
            if let Some(text) = &res.text {
                chunks.push(text.trim_end_matches('\n').to_string());
            }
        }
        chunks.join("\n")
    }
}

impl std::fmt::Display for Execution {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut parts: Vec<String> = Vec::new();
        if !self.logs.stdout.is_empty() || !self.result.is_empty() {
            parts.push(self.text());
        }
        if !self.logs.stderr.is_empty() {
            let stderr = self
                .logs
                .stderr
                .iter()
                .map(|m| m.text.trim_end_matches('\n'))
                .collect::<Vec<_>>()
                .join("\n");
            parts.push(format!("[stderr]\n{stderr}"));
        }
        if let Some(err) = &self.error {
            parts.push(format!("[error] {}: {}", err.name, err.value));
        }
        f.write_str(&parts.join("\n"))
    }
}

/// Async output handler type (Python `AsyncOutputHandler`).
pub type AsyncOutputHandler = std::sync::Arc<
    dyn Fn(serde_json::Value) -> futures::future::BoxFuture<'static, ()> + Send + Sync,
>;

/// Grouped execution event handlers.
#[derive(Clone, Default)]
pub struct ExecutionHandlers {
    pub on_stdout: Option<AsyncOutputHandler>,
    pub on_stderr: Option<AsyncOutputHandler>,
    pub on_result: Option<AsyncOutputHandler>,
    pub on_execution_complete: Option<AsyncOutputHandler>,
    pub on_error: Option<AsyncOutputHandler>,
    pub on_init: Option<AsyncOutputHandler>,
    /// When true, messages are only delivered to handlers (no accumulation).
    pub skip_accumulation: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunCommandOpts {
    #[serde(default)]
    pub background: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub working_directory: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none", with = "opt_secs")]
    pub timeout: Option<Duration>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uid: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gid: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub envs: Option<HashMap<String, String>>,
}

impl RunCommandOpts {
    /// `gid` requires `uid` to match the server contract.
    pub fn validate(&self) -> Result<(), crate::exceptions::InvalidArgumentException> {
        if self.gid.is_some() && self.uid.is_none() {
            return Err(crate::exceptions::InvalidArgumentException::new(
                "uid is required when gid is provided",
            ));
        }
        Ok(())
    }
}

mod opt_secs {
    use std::time::Duration;

    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(d: &Option<Duration>, s: S) -> Result<S::Ok, S::Error> {
        match d {
            Some(d) => s.serialize_f64(d.as_secs_f64()),
            None => s.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Duration>, D::Error> {
        let opt = Option::<f64>::deserialize(d)?;
        Ok(opt.map(Duration::from_secs_f64))
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandStatus {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub running: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit_code: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub started_at: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finished_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandLogs {
    #[serde(default)]
    pub content: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<i64>,
}
