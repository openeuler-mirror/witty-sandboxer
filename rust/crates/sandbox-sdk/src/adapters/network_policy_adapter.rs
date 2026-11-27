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

