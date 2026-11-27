//! Read/replace/patch egress policy intent without exposing the loopback
//! handler (`api/network_policy.py`).
//!
//! For non-fsb sandboxes the Python route proxies to the sandbox-side egress
//! sidecar on port 18080. The Rust port delegates that to `api::proxy`; the
//! fsb path delegates to the fast-sandbox service (skeleton).

use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;

use crate::api::error::ApiError;
use crate::api::schema::{NetworkPolicy, NetworkRule};

/// Shared handle for the fsb policy backend. The Python implementation reads
/// `lifecycle.sandbox_service`; here we surface the same capability as a trait
/// so fsb providers can plug in.
pub trait FsbPolicyBackend: Send + Sync {
    fn get_network_policy(&self, sandbox_id: &str) -> Result<serde_json::Value, ApiError>;
    fn replace_network_policy(
        &self,
        sandbox_id: &str,
        policy: NetworkPolicy,
    ) -> Result<serde_json::Value, ApiError>;
    fn patch_network_policy(
        &self,
        sandbox_id: &str,
        rules: Vec<NetworkRule>,
    ) -> Result<serde_json::Value, ApiError>;
    fn delete_network_policy_rules(
        &self,
        sandbox_id: &str,
        targets: Vec<String>,
    ) -> Result<serde_json::Value, ApiError>;
}

/// Placeholder backend until the fast-sandbox service is ported.
pub struct UnimplementedFsbPolicyBackend;

