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
