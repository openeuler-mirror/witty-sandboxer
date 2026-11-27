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

fn unsupported() -> ApiError {
    ApiError::not_implemented("fsb network policy backend not implemented yet")
}

impl FsbPolicyBackend for UnimplementedFsbPolicyBackend {
    fn get_network_policy(&self, _id: &str) -> Result<serde_json::Value, ApiError> {
        Err(unsupported())
    }
    fn replace_network_policy(
        &self,
        _id: &str,
        _p: NetworkPolicy,
    ) -> Result<serde_json::Value, ApiError> {
        Err(unsupported())
    }
    fn patch_network_policy(
        &self,
        _id: &str,
        _r: Vec<NetworkRule>,
    ) -> Result<serde_json::Value, ApiError> {
        Err(unsupported())
    }
    fn delete_network_policy_rules(
        &self,
        _id: &str,
        _t: Vec<String>,
    ) -> Result<serde_json::Value, ApiError> {
        Err(unsupported())
    }
}

#[derive(Clone)]
pub struct PolicyState {
    pub fsb: std::sync::Arc<dyn FsbPolicyBackend>,
}

impl Default for PolicyState {
    fn default() -> Self {
        Self {
            fsb: std::sync::Arc::new(UnimplementedFsbPolicyBackend),
        }
    }
}

fn is_fsb(sandbox_id: &str) -> bool {
    sandbox_id.starts_with("fsb-")
}

pub async fn get_network_policy(
    State(state): State<PolicyState>,
    Path(sandbox_id): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    if is_fsb(&sandbox_id) {
        return Ok(Json(state.fsb.get_network_policy(&sandbox_id)?));
    }
    // TODO(rust-rewrite): proxy to the sandbox egress sidecar (port 18080).
    Err(ApiError::not_implemented(
        "network policy proxying for non-fsb sandboxes is not implemented yet",
    ))
}

pub async fn replace_network_policy(
    State(state): State<PolicyState>,
    Path(sandbox_id): Path<String>,
    Json(policy): Json<NetworkPolicy>,
) -> Result<Json<serde_json::Value>, ApiError> {
    if is_fsb(&sandbox_id) {
        return Ok(Json(state.fsb.replace_network_policy(&sandbox_id, policy)?));
    }
    Err(ApiError::not_implemented(
        "network policy proxying for non-fsb sandboxes is not implemented yet",
    ))
}

pub async fn patch_network_policy(
    State(state): State<PolicyState>,
    Path(sandbox_id): Path<String>,
    Json(rules): Json<Vec<NetworkRule>>,
) -> Result<Json<serde_json::Value>, ApiError> {
    if is_fsb(&sandbox_id) {
        return Ok(Json(state.fsb.patch_network_policy(&sandbox_id, rules)?));
    }
    Err(ApiError::not_implemented(
        "network policy proxying for non-fsb sandboxes is not implemented yet",
    ))
}

#[derive(Debug, Deserialize)]
struct DeletePolicyQuery {
    #[serde(default)]
    targets: Vec<String>,
}

pub async fn delete_network_policy(
    State(state): State<PolicyState>,
    Path(sandbox_id): Path<String>,
    axum::extract::Query(q): axum::extract::Query<DeletePolicyQuery>,
) -> Result<Json<serde_json::Value>, ApiError> {
    if is_fsb(&sandbox_id) {
        return Ok(Json(
            state.fsb.delete_network_policy_rules(&sandbox_id, q.targets)?,
        ));
    }
    Err(ApiError::not_implemented(
        "network policy proxying for non-fsb sandboxes is not implemented yet",
    ))
}

pub fn router() -> Router {
    Router::new()
        .route(
            "/sandboxes/:sandbox_id/networkpolicy",
            get(get_network_policy)
                .put(replace_network_policy)
                .patch(patch_network_policy)
                .delete(delete_network_policy),
        )
        .with_state(PolicyState::default())
}
