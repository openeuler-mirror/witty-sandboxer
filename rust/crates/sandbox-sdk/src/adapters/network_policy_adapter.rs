//! Port of `opensandbox/adapters/network_policy_adapter.py`.
//!
//! Lifecycle control-plane egress policy for template-origin sandboxes; the
//! policy intent is persisted through `/sandboxes/{sandboxId}/networkpolicy`
//! instead of the sandbox-side egress sidecar.

use std::collections::HashMap;

use async_trait::async_trait;
use reqwest::Method;

use crate::adapters::converter::response_handler::{ensure_success, parse_json};
use crate::adapters::{bearer_headers, quote_path_segment, require_client, send_request};
use crate::config::ConnectionConfig;
use crate::exceptions::{Result, SandboxException};
use crate::models::sandboxes::{
    Credential, CredentialBinding, CredentialBindingListResponse, CredentialBindingMetadata,
    CredentialBindingMutationSet, CredentialListResponse, CredentialMetadata,
    CredentialMutationSet, CredentialVaultState, NetworkPolicy, NetworkRule,
};
use crate::services::egress::{CredentialVault, Egress};

pub struct NetworkPolicyAdapter {
    config: ConnectionConfig,
    sandbox_id: String,
}

impl NetworkPolicyAdapter {
    pub fn new(config: ConnectionConfig, sandbox_id: String) -> Self {
        Self { config, sandbox_id }
    }

    fn url(&self, suffix: &str) -> String {
        format!(
            "{}/sandboxes/{}/{}",
            self.config.get_base_url(),
            quote_path_segment(&self.sandbox_id),
            suffix
        )
    }

    async fn request(
        &self,
        method: Method,
        suffix: &str,
        body: Option<serde_json::Value>,
    ) -> Result<serde_json::Value> {
        let client = require_client(&self.config)?;
        let response = send_request(
            &client,
            method,
            self.url(suffix),
            &self.config.retry_policy,
            bearer_headers(&self.config),
            body,
        )
        .await?;
        let response = ensure_success(response).await?;
        if response.status() == reqwest::StatusCode::NO_CONTENT {
            return Ok(serde_json::Value::Null);
        }
        parse_json(response).await
    }
}

fn decode<T: serde::de::DeserializeOwned>(value: serde_json::Value) -> Result<T> {
    serde_json::from_value(value).map_err(|error| SandboxException::new(error.to_string()))
}

#[async_trait]
impl CredentialVault for NetworkPolicyAdapter {
    async fn create(
        &self,
        credentials: Vec<Credential>,
        bindings: Vec<CredentialBinding>,
    ) -> Result<CredentialVaultState> {
        let body = serde_json::json!({ "credentials": credentials, "bindings": bindings });
        decode(self.request(Method::POST, "credential-vault", Some(body)).await?)
    }

    async fn get(&self) -> Result<CredentialVaultState> {
        decode(self.request(Method::GET, "credential-vault", None).await?)
    }

    async fn patch(
        &self,
        expected_revision: Option<i64>,
        credentials: Option<CredentialMutationSet>,
        bindings: Option<CredentialBindingMutationSet>,
    ) -> Result<CredentialVaultState> {
        let body = serde_json::json!({
            "expectedRevision": expected_revision,
            "credentials": credentials,
            "bindings": bindings,
        });
        decode(self.request(Method::PATCH, "credential-vault", Some(body)).await?)
    }

    async fn delete(&self) -> Result<()> {
        self.request(Method::DELETE, "credential-vault", None).await?;
        Ok(())
    }

    async fn list_credentials(&self) -> Result<CredentialListResponse> {
        decode(
            self.request(Method::GET, "credential-vault/credentials", None)
                .await?,
        )
    }

    async fn get_credential(&self, name: &str) -> Result<CredentialMetadata> {
        decode(
            self.request(
                Method::GET,
                &format!("credential-vault/credentials/{}", quote_path_segment(name)),
                None,
            )
            .await?,
        )
    }

    async fn list_bindings(&self) -> Result<CredentialBindingListResponse> {
        decode(
            self.request(Method::GET, "credential-vault/bindings", None)
                .await?,
        )
    }

    async fn get_binding(&self, name: &str) -> Result<CredentialBindingMetadata> {
        decode(
            self.request(
                Method::GET,
                &format!("credential-vault/bindings/{}", quote_path_segment(name)),
                None,
            )
            .await?,
        )
    }
}

#[async_trait]
impl Egress for NetworkPolicyAdapter {
    async fn get_policy(&self) -> Result<NetworkPolicy> {
        decode(self.request(Method::GET, "networkpolicy", None).await?)
    }

    async fn patch_rules(&self, rules: Vec<NetworkRule>) -> Result<()> {
        let body = serde_json::json!({ "rules": rules });
        self.request(Method::PATCH, "networkpolicy", Some(body)).await?;
        Ok(())
    }

    async fn delete_rules(&self, targets: Vec<String>) -> Result<()> {
        let body = serde_json::json!({ "targets": targets });
        self.request(Method::DELETE, "networkpolicy", Some(body)).await?;
        Ok(())
    }
}

/// Headers used by the control-plane variant (kept for parity with Python).
pub(crate) fn control_plane_headers(config: &ConnectionConfig) -> HashMap<String, String> {
    bearer_headers(config)
}
