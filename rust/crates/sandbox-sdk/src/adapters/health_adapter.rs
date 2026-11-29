//! Port of `opensandbox/adapters/health_adapter.py`.

use std::collections::HashMap;

use async_trait::async_trait;
use reqwest::Method;

use crate::adapters::{require_client, send_request};
use crate::config::ConnectionConfig;
use crate::exceptions::Result;
use crate::models::sandboxes::SandboxEndpoint;
use crate::services::health::Health;

/// Health checks against execd (`GET {endpoint}/ping`).
pub struct HealthAdapter {
    config: ConnectionConfig,
    endpoint: SandboxEndpoint,
}

impl HealthAdapter {
    pub fn new(config: ConnectionConfig, endpoint: SandboxEndpoint) -> Self {
        Self { config, endpoint }
    }
}

#[async_trait]
impl Health for HealthAdapter {
    async fn ping(&self, sandbox_id: &str) -> Result<bool> {
        let client = require_client(&self.config)?;
        let url = format!("{}/ping", self.endpoint.endpoint.trim_end_matches('/'));
        let mut headers: HashMap<String, String> =
            self.endpoint.build_request_headers(&self.config);
        headers.insert("OPEN-SANDBOX-SANDBOX-ID".to_string(), sandbox_id.to_string());
        let response = send_request(
            &client,
            Method::GET,
            url,
            &self.config.retry_policy,
            headers,
            None,
        )
        .await?;
        Ok(response.status().is_success())
    }
}
