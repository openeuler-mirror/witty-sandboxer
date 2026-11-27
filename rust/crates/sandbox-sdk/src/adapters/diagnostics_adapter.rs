//! Port of `opensandbox/adapters/diagnostics_adapter.py`.

use std::collections::HashMap;

use async_trait::async_trait;
use reqwest::Method;

use crate::adapters::converter::diagnostic_model_converter::DiagnosticModelConverter;
use crate::adapters::converter::response_handler::{ensure_success, read_text};
use crate::adapters::{bearer_headers, quote_path_segment, require_client, send_request};
use crate::config::ConnectionConfig;
use crate::exceptions::Result;
use crate::models::diagnostics::DiagnosticContent;
use crate::services::diagnostics::Diagnostics;

/// DevOps diagnostics backed by the lifecycle control plane.
pub struct DiagnosticsAdapter {
    config: ConnectionConfig,
}

impl DiagnosticsAdapter {
    pub fn new(config: ConnectionConfig) -> Self {
        Self { config }
    }

    async fn fetch(&self, sandbox_id: &str, kind: &str, scope: &str) -> Result<DiagnosticContent> {
        let client = require_client(&self.config)?;
        let url = format!(
            "{}/sandboxes/{}/diagnostics/{}?scope={}",
            self.config.get_base_url(),
            quote_path_segment(sandbox_id),
            kind,
            quote_path_segment(scope)
        );
        let response = send_request(
            &client,
            Method::GET,
            url,
            &self.config.retry_policy,
            bearer_headers(&self.config),
            None,
        )
        .await?;
        let response = ensure_success(response).await?;
        let media_type = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .map(|value| value.to_string());
        let body = read_text(response).await?;
        Ok(DiagnosticModelConverter::from_response(
            scope,
            media_type.as_deref(),
            body,
        ))
    }
}

#[async_trait]
impl Diagnostics for DiagnosticsAdapter {
    async fn get_logs(&self, scope: &str) -> Result<DiagnosticContent> {
        let sandbox_id = scope_sandbox_id(scope);
        self.fetch(&sandbox_id, "logs", scope).await
    }

    async fn get_events(&self, scope: &str) -> Result<DiagnosticContent> {
        let sandbox_id = scope_sandbox_id(scope);
        self.fetch(&sandbox_id, "events", scope).await
    }
}

/// Python passes the sandbox id separately; the Rust trait carries it inside
/// the scope string (`{sandbox_id}:{scope}`) as documented on `Sandbox`.
fn scope_sandbox_id(scope: &str) -> String {
    match scope.split_once(':') {
        Some((sandbox_id, _)) => sandbox_id.to_string(),
        None => scope.to_string(),
    }
}

/// Convenience headers helper shared with the sandbox facade.
pub(crate) fn diagnostics_headers(config: &ConnectionConfig) -> HashMap<String, String> {
    bearer_headers(config)
}
