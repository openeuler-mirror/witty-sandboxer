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
