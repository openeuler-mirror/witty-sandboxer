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

#[derive(Debug, Deserialize)]
struct SummaryQuery {
    #[serde(default = "default_summary_tail")]
    tail: usize,
    #[serde(default = "default_summary_event_limit")]
    event_limit: usize,
}

fn default_summary_tail() -> usize {
    50
}
fn default_summary_event_limit() -> usize {
    20
}

fn diagnostic_inline_response(result: DiagnosticResult) -> Response {
    let mut payload = json!({
        "sandboxId": result.sandbox_id,
        "kind": result.kind.as_str(),
        "scope": result.scope,
        "delivery": "inline",
        "contentType": "text/plain; charset=utf-8",
        "content": result.content,
        "contentLength": result.content.as_bytes().len(),
        "truncated": result.truncated,
    });
    if !result.warnings.is_empty() {
        payload["warnings"] = json!(result.warnings);
    }
    (StatusCode::OK, Json(payload)).into_response()
}

fn deprecated_plain_text(content: String) -> Response {
    (
        StatusCode::OK,
        [(header::HeaderName::from_static("deprecation"), "true")],
        content,
    )
        .into_response()
}

pub async fn get_sandbox_logs(
    Path(sandbox_id): Path<String>,
