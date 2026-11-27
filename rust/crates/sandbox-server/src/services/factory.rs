//! Sandbox service factory (`services/factory.py`).
//!
//! Selects a runtime-specific `SandboxService` implementation from config.
//! Docker/Kubernetes/fast-sandbox providers are still skeletons, so the factory
//! returns an `UnimplementedSandboxService` that surfaces a clear 501 for every
//! operation. This keeps the HTTP surface wired end-to-end while provider work
//! lands incrementally.

use std::sync::{Arc, OnceLock};

use async_trait::async_trait;

use crate::api::error::ApiError;
use crate::api::schema::{
    CreateSandboxRequest, CreateSandboxResponse, Endpoint, ListSandboxesRequest,
    ListSandboxesResponse, PatchSandboxMetadataRequest, RenewSandboxExpirationRequest,
    RenewSandboxExpirationResponse, Sandbox,
};
use crate::services::diagnostics::DiagnosticResult;
use crate::services::sandbox_service::SandboxService;

fn unsupported(op: &str) -> ApiError {
    ApiError::not_implemented(format!(
        "runtime provider not yet implemented for '{op}' (see services::docker / services::k8s)"
    ))
}

/// Fallback service returned until a concrete runtime provider is ported.
pub struct UnimplementedSandboxService {
    pub runtime: String,
}

impl UnimplementedSandboxService {
    pub fn new(runtime: impl Into<String>) -> Self {
        Self {
            runtime: runtime.into(),
        }
    }
}

#[async_trait]
impl SandboxService for UnimplementedSandboxService {
    async fn create_sandbox(
        &self,
        _request: CreateSandboxRequest,
    ) -> Result<CreateSandboxResponse, ApiError> {
