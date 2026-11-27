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
