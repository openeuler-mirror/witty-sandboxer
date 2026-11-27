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
        Err(unsupported("create_sandbox"))
    }
    fn list_sandboxes(&self, _r: ListSandboxesRequest) -> Result<ListSandboxesResponse, ApiError> {
        Err(unsupported("list_sandboxes"))
    }
    fn get_sandbox(&self, _id: &str) -> Result<Sandbox, ApiError> {
        Err(unsupported("get_sandbox"))
    }
    fn delete_sandbox(&self, _id: &str) -> Result<(), ApiError> {
        Err(unsupported("delete_sandbox"))
    }
    fn pause_sandbox(&self, _id: &str) -> Result<(), ApiError> {
        Err(unsupported("pause_sandbox"))
    }
    fn resume_sandbox(&self, _id: &str) -> Result<(), ApiError> {
        Err(unsupported("resume_sandbox"))
    }
    fn renew_expiration(
        &self,
        _id: &str,
        _r: RenewSandboxExpirationRequest,
    ) -> Result<RenewSandboxExpirationResponse, ApiError> {
        Err(unsupported("renew_expiration"))
    }
    fn patch_sandbox_metadata(
        &self,
        _id: &str,
        _p: PatchSandboxMetadataRequest,
    ) -> Result<Sandbox, ApiError> {
        Err(unsupported("patch_sandbox_metadata"))
    }
    fn get_sandbox_log_diagnostics(
        &self,
        _id: &str,
        _scope: &str,
    ) -> Result<DiagnosticResult, ApiError> {
        Err(unsupported("get_sandbox_log_diagnostics"))
    }
    fn get_sandbox_event_diagnostics(
        &self,
        _id: &str,
        _scope: &str,
    ) -> Result<DiagnosticResult, ApiError> {
        Err(unsupported("get_sandbox_event_diagnostics"))
    }
    fn get_sandbox_logs(
        &self,
        _id: &str,
        _tail: usize,
        _since: Option<&str>,
        _container: Option<&str>,
    ) -> Result<String, ApiError> {
        Err(unsupported("get_sandbox_logs"))
    }
    fn get_sandbox_inspect(&self, _id: &str) -> Result<String, ApiError> {
        Err(unsupported("get_sandbox_inspect"))
    }
    fn get_sandbox_events(&self, _id: &str, _limit: usize) -> Result<String, ApiError> {
        Err(unsupported("get_sandbox_events"))
    }
    fn get_endpoint(
        &self,
        _id: &str,
        _port: u16,
        _internal: bool,
        _expires: Option<i64>,
        _proxy_host: bool,
    ) -> Result<Endpoint, ApiError> {
        Err(unsupported("get_endpoint"))
    }
}

/// Build the runtime-specific service from config (`create_sandbox_service`).
pub fn create_sandbox_service() -> Arc<dyn SandboxService> {
    let runtime = crate::config::get_config().runtime.runtime_type.clone();
    // TODO(rust-rewrite): dispatch to Docker/K8s/fast-sandbox providers based on
    // `runtime`; those providers live in `services::docker` / `services::k8s`
    // and `services::fast_sandbox` and are not wired yet.
    Arc::new(UnimplementedSandboxService::new(runtime))
}

static SANDBOX_SERVICE: OnceLock<Arc<dyn SandboxService>> = OnceLock::new();

/// Process-wide sandbox service singleton (mirrors `api.lifecycle.sandbox_service`).
pub fn sandbox_service() -> &'static Arc<dyn SandboxService> {
    SANDBOX_SERVICE.get_or_init(create_sandbox_service)
}

/// Override the singleton (used by tests / alternate entry points).
pub fn set_sandbox_service(service: Arc<dyn SandboxService>) -> Result<(), Arc<dyn SandboxService>> {
    SANDBOX_SERVICE.set(service)
}
