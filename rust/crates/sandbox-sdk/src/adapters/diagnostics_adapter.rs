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
