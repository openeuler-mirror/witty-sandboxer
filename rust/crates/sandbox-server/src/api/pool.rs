//! Pool resource management routes (`api/pool.py`).
//!
//! Pools are only available on the Kubernetes runtime. The Rust port keeps the
//! routes registered unconditionally and returns a clear 501 when the runtime
//! is not Kubernetes or the provider is not yet ported.

use std::sync::{Arc, OnceLock};

use axum::extract::{Path, Json};
use axum::http::StatusCode;
use axum::routing::get;
use axum::Router;

use crate::api::error::ApiError;
use crate::api::schema::{
    CreatePoolRequest, ListPoolsResponse, PoolResponse, UpdatePoolRequest,
};
use crate::services::constants::SandboxErrorCodes;

/// Pool service surface used by the routes.
pub trait PoolServiceApi: Send + Sync {
    fn create_pool(&self, request: CreatePoolRequest) -> Result<PoolResponse, ApiError>;
    fn list_pools(&self) -> Result<ListPoolsResponse, ApiError>;
    fn get_pool(&self, name: &str) -> Result<PoolResponse, ApiError>;
    fn update_pool(&self, name: &str, request: UpdatePoolRequest) -> Result<PoolResponse, ApiError>;
    fn delete_pool(&self, name: &str) -> Result<(), ApiError>;
}

pub struct UnimplementedPoolService;

fn not_supported() -> ApiError {
    ApiError::new(
        StatusCode::NOT_IMPLEMENTED,
        SandboxErrorCodes::K8S_POOL_NOT_SUPPORTED,
        "Pool management is only available when runtime.type is 'kubernetes'.",
    )
}

impl PoolServiceApi for UnimplementedPoolService {
    fn create_pool(&self, _r: CreatePoolRequest) -> Result<PoolResponse, ApiError> {
        Err(not_supported())
    }
    fn list_pools(&self) -> Result<ListPoolsResponse, ApiError> {
        Err(not_supported())
    }
    fn get_pool(&self, _n: &str) -> Result<PoolResponse, ApiError> {
        Err(not_supported())
    }
    fn update_pool(&self, _n: &str, _r: UpdatePoolRequest) -> Result<PoolResponse, ApiError> {
        Err(not_supported())
    }
    fn delete_pool(&self, _n: &str) -> Result<(), ApiError> {
        Err(not_supported())
    }
}

static POOL_SERVICE: OnceLock<Arc<dyn PoolServiceApi>> = OnceLock::new();

fn pool_service() -> &'static Arc<dyn PoolServiceApi> {
    POOL_SERVICE.get_or_init(|| Arc::new(UnimplementedPoolService))
}

pub async fn create_pool(Json(request): Json<CreatePoolRequest>) -> Result<(StatusCode, Json<PoolResponse>), ApiError> {
