//! Retry policy, event and cause enums (`transport/retry.py`). No HTTP dependency.

use std::collections::HashSet;
use std::time::Duration;

use serde::{Deserialize, Serialize};

/// RFC 9110 §9.2.2 idempotent methods.
pub const IDEMPOTENT_METHODS: &[&str] = &["GET", "HEAD", "PUT", "DELETE", "OPTIONS"];

pub fn is_idempotent_method(method: &str) -> bool {
    IDEMPOTENT_METHODS
        .iter()
        .any(|m| m.eq_ignore_ascii_case(method))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum JitterMode {
    None,
    Full,
    Decorrelated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RetryCause {
    PreSend,
    OpaqueTransport,
    ReadTimeout,
    WriteTimeout,
    UnexpectedEof,
    Status408,
    Status425,
    Status429,
    Status500,
    Status502,
    Status503,
    Status504,
    StatusOther,
}

impl RetryCause {
    pub fn for_status(status_code: u16) -> Self {
        match status_code {
            408 => Self::Status408,
            425 => Self::Status425,
