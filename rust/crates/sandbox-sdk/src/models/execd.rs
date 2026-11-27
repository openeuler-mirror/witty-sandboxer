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

