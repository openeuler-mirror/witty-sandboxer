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
    Query(q): Query<LogsQuery>,
) -> Result<Response, ApiError> {
    if let Some(scope) = q.scope {
        let result = sandbox_service().get_sandbox_log_diagnostics(&sandbox_id, &scope)?;
        return Ok(diagnostic_inline_response(result));
    }
    let text = sandbox_service().get_sandbox_logs(
        &sandbox_id,
        q.tail,
        q.since.as_deref(),
        q.container.as_deref(),
    )?;
    Ok(deprecated_plain_text(text))
}

pub async fn get_sandbox_inspect(Path(sandbox_id): Path<String>) -> Result<Response, ApiError> {
    let text = sandbox_service().get_sandbox_inspect(&sandbox_id)?;
    Ok((StatusCode::OK, text).into_response())
}

pub async fn get_sandbox_events(
    Path(sandbox_id): Path<String>,
    Query(q): Query<EventsQuery>,
) -> Result<Response, ApiError> {
    if let Some(scope) = q.scope {
        let result = sandbox_service().get_sandbox_event_diagnostics(&sandbox_id, &scope)?;
        return Ok(diagnostic_inline_response(result));
    }
    let text = sandbox_service().get_sandbox_events(&sandbox_id, q.limit)?;
    Ok(deprecated_plain_text(text))
}

pub async fn get_sandbox_diagnostics_summary(
    Path(sandbox_id): Path<String>,
    Query(q): Query<SummaryQuery>,
) -> Result<Response, ApiError> {
    let mut sections: Vec<String> = Vec::new();
    sections.push("=".repeat(72));
    sections.push("SANDBOX DIAGNOSTICS SUMMARY".to_string());
    sections.push(format!("Sandbox ID: {sandbox_id}"));
    sections.push("=".repeat(72));

    sections.push(String::new());
    sections.push("-".repeat(40));
    sections.push("INSPECT".to_string());
    sections.push("-".repeat(40));
    match sandbox_service().get_sandbox_inspect(&sandbox_id) {
        Ok(text) => sections.push(text),
        Err(err) => return Err(err),
    }

    sections.push(String::new());
    sections.push("-".repeat(40));
    sections.push("EVENTS".to_string());
    sections.push("-".repeat(40));
    match sandbox_service().get_sandbox_events(&sandbox_id, q.event_limit) {
        Ok(text) => sections.push(text),
        Err(err) => return Err(err),
    }

    sections.push(String::new());
    sections.push("-".repeat(40));
    sections.push(format!("LOGS (last {} lines)", q.tail));
    sections.push("-".repeat(40));
    match sandbox_service().get_sandbox_logs(&sandbox_id, q.tail, None, None) {
        Ok(text) => sections.push(text),
        Err(err) => return Err(err),
    }

    Ok((StatusCode::OK, sections.join("\n") + "\n").into_response())
}

pub fn router() -> Router {
    Router::new()
        .route("/sandboxes/:sandbox_id/diagnostics/logs", get(get_sandbox_logs))
        .route(
            "/sandboxes/:sandbox_id/diagnostics/inspect",
            get(get_sandbox_inspect),
        )
        .route(
            "/sandboxes/:sandbox_id/diagnostics/events",
            get(get_sandbox_events),
        )
        .route(
            "/sandboxes/:sandbox_id/diagnostics/summary",
            get(get_sandbox_diagnostics_summary),
        )
}
