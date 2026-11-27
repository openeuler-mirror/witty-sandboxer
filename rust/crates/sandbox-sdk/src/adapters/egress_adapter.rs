//! Port of `opensandbox/adapters/egress_adapter.py`.
//!
//! Direct sandbox-side egress policy + credential-vault API (execd sidecar).

use std::collections::HashMap;

use async_trait::async_trait;
use reqwest::Method;

use crate::adapters::converter::response_handler::{ensure_success, parse_json};
use crate::adapters::{require_client, send_request};
use crate::config::ConnectionConfig;
use crate::exceptions::Result;
use crate::models::sandboxes::{
    Credential, CredentialBinding, CredentialBindingListResponse, CredentialBindingMetadata,
    CredentialBindingMutationSet, CredentialListResponse, CredentialMetadata,
    CredentialMutationSet, CredentialVaultState, NetworkPolicy, NetworkRule, SandboxEndpoint,
};
use crate::services::egress::Egress;

pub struct EgressAdapter {
    config: ConnectionConfig,
    endpoint: SandboxEndpoint,
}

impl EgressAdapter {
    pub fn new(config: ConnectionConfig, endpoint: SandboxEndpoint) -> Self {
        Self { config, endpoint }
    }

    fn url(&self, path: &str) -> String {
        format!(
            "{}{}",
            self.endpoint.endpoint.trim_end_matches('/'),
            path
        )
    }

    async fn request(
        &self,
        method: Method,
        path: &str,
        body: Option<serde_json::Value>,
    ) -> Result<serde_json::Value> {
        let client = require_client(&self.config)?;
        let headers: HashMap<String, String> = self.endpoint.build_request_headers(&self.config);
        let response = send_request(
            &client,
            method,
            self.url(path),
            &self.config.retry_policy,
            headers,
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

#[async_trait]
impl crate::services::egress::CredentialVault for EgressAdapter {
    async fn create(
        &self,
        credentials: Vec<Credential>,
        bindings: Vec<CredentialBinding>,
    ) -> Result<CredentialVaultState> {
        let body = serde_json::json!({ "credentials": credentials, "bindings": bindings });
        let value = self.request(Method::POST, "/credential-vault", Some(body)).await?;
        Ok(serde_json::from_value(value)
            .map_err(|error| crate::exceptions::SandboxException::new(error.to_string()))?)
    }

    async fn get(&self) -> Result<CredentialVaultState> {
        let value = self.request(Method::GET, "/credential-vault", None).await?;
        Ok(serde_json::from_value(value)
            .map_err(|error| crate::exceptions::SandboxException::new(error.to_string()))?)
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
        let value = self.request(Method::PATCH, "/credential-vault", Some(body)).await?;
        Ok(serde_json::from_value(value)
            .map_err(|error| crate::exceptions::SandboxException::new(error.to_string()))?)
    }

    async fn delete(&self) -> Result<()> {
        self.request(Method::DELETE, "/credential-vault", None).await?;
        Ok(())
    }

    async fn list_credentials(&self) -> Result<CredentialListResponse> {
        let value = self
            .request(Method::GET, "/credential-vault/credentials", None)
            .await?;
        Ok(serde_json::from_value(value)
            .map_err(|error| crate::exceptions::SandboxException::new(error.to_string()))?)
    }

    async fn get_credential(&self, name: &str) -> Result<CredentialMetadata> {
        let value = self
            .request(
                Method::GET,
                &format!("/credential-vault/credentials/{name}"),
                None,
            )
            .await?;
        Ok(serde_json::from_value(value)
            .map_err(|error| crate::exceptions::SandboxException::new(error.to_string()))?)
    }

    async fn list_bindings(&self) -> Result<CredentialBindingListResponse> {
        let value = self
            .request(Method::GET, "/credential-vault/bindings", None)
            .await?;
        Ok(serde_json::from_value(value)
            .map_err(|error| crate::exceptions::SandboxException::new(error.to_string()))?)
    }

    async fn get_binding(&self, name: &str) -> Result<CredentialBindingMetadata> {
        let value = self
            .request(
                Method::GET,
                &format!("/credential-vault/bindings/{name}"),
                None,
            )
            .await?;
        Ok(serde_json::from_value(value)
            .map_err(|error| crate::exceptions::SandboxException::new(error.to_string()))?)
    }
}

#[async_trait]
impl Egress for EgressAdapter {
    async fn get_policy(&self) -> Result<NetworkPolicy> {
        let value = self.request(Method::GET, "/policy", None).await?;
        Ok(serde_json::from_value(value)
            .map_err(|error| crate::exceptions::SandboxException::new(error.to_string()))?)
    }

    async fn patch_rules(&self, rules: Vec<NetworkRule>) -> Result<()> {
        let body = serde_json::json!({ "rules": rules });
        self.request(Method::PATCH, "/policy/rules", Some(body)).await?;
        Ok(())
    }

    async fn delete_rules(&self, targets: Vec<String>) -> Result<()> {
        let body = serde_json::json!({ "targets": targets });
        self.request(Method::DELETE, "/policy/rules", Some(body)).await?;
        Ok(())
    }
}
