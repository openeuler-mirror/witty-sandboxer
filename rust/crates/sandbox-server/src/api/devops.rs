//! DevOps diagnostics routes (`api/devops.py`).
//!
//! Requests carrying `scope` return a stable Diagnostics JSON descriptor;
//! requests without `scope` fall back to the deprecated plain-text behaviour.

use axum::extract::{Path, Query};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;

use crate::api::error::ApiError;
use crate::services::diagnostics::DiagnosticResult;
use crate::services::factory::sandbox_service;

#[derive(Debug, Deserialize)]
struct LogsQuery {
    #[serde(default)]
    scope: Option<String>,
    #[serde(default = "default_tail")]
    tail: usize,
    #[serde(default)]
    since: Option<String>,
    #[serde(default)]
    container: Option<String>,
}

fn default_tail() -> usize {
    100
}

#[derive(Debug, Deserialize)]
struct EventsQuery {
    #[serde(default)]
    scope: Option<String>,
    #[serde(default = "default_event_limit")]
    limit: usize,
}

fn default_event_limit() -> usize {
    50
}
