//! Sandbox service layer trait and helpers (`services/sandbox_service.py`).
//!
//! The Python `SandboxService` ABC is expressed here as an `async_trait` to
//! allow both Docker and Kubernetes providers to implement it.

use std::collections::BTreeMap;
use std::net::{SocketAddr, UdpSocket};

use async_trait::async_trait;

use crate::api::error::ApiError;
use crate::api::schema::{
    CreateSandboxRequest, CreateSandboxResponse, Endpoint, ListSandboxesRequest,
    ListSandboxesResponse, PatchSandboxMetadataRequest, RenewSandboxExpirationRequest,
    RenewSandboxExpirationResponse, Sandbox,
};
use crate::services::constants::RESERVED_LABEL_PREFIX;
use crate::services::diagnostics::DiagnosticResult;
use crate::services::validators::ensure_valid_port;

/// Abstract service interface for sandbox lifecycle operations.
#[async_trait]
pub trait SandboxService: Send + Sync {
    /// Inject a tenant provider (no-op for non-K8s implementations).
    fn set_tenant_provider(&self, _provider: std::sync::Arc<dyn crate::tenants::provider::TenantProvider>) {}

    /// Release service-owned background readers and connections.
    fn close(&self) {}

    async fn create_sandbox(
        &self,
        request: CreateSandboxRequest,
    ) -> Result<CreateSandboxResponse, ApiError>;

    fn list_sandboxes(&self, request: ListSandboxesRequest) -> Result<ListSandboxesResponse, ApiError>;

    fn get_sandbox(&self, sandbox_id: &str) -> Result<Sandbox, ApiError>;

    fn delete_sandbox(&self, sandbox_id: &str) -> Result<(), ApiError>;

    fn pause_sandbox(&self, sandbox_id: &str) -> Result<(), ApiError>;

    fn resume_sandbox(&self, sandbox_id: &str) -> Result<(), ApiError>;

    fn renew_expiration(
