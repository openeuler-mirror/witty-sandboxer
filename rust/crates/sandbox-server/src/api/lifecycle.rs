//! API routes for the OpenSandbox Lifecycle API (`api/lifecycle.py`).
//!
//! Routes stay thin: all business logic is delegated to `SandboxService` and
//! the snapshot service. Mirrors the Python handlers and status codes.

use std::sync::{Arc, OnceLock};

use axum::extract::{Path, Query};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use serde::Deserialize;

use crate::api::error::ApiError;
use crate::api::schema::{
    CreateSandboxRequest, CreateSandboxResponse, CreateSnapshotRequest, Endpoint,
    ListSandboxesRequest, ListSandboxesResponse, ListSnapshotsRequest, ListSnapshotsResponse,
    PaginationRequest, PatchSandboxMetadataRequest, RenewSandboxExpirationRequest,
    RenewSandboxExpirationResponse, Sandbox, SandboxFilter, Snapshot, SnapshotFilter,
};
use crate::services::factory::sandbox_service;

/// Snapshot service surface used by the lifecycle routes.
pub trait SnapshotServiceApi: Send + Sync {
    fn create_snapshot(
        &self,
        sandbox_id: &str,
        request: CreateSnapshotRequest,
    ) -> Result<Snapshot, ApiError>;
    fn list_snapshots(&self, request: ListSnapshotsRequest) -> Result<ListSnapshotsResponse, ApiError>;
    fn get_snapshot(&self, snapshot_id: &str) -> Result<Snapshot, ApiError>;
    fn delete_snapshot(&self, snapshot_id: &str) -> Result<(), ApiError>;
    fn start_background_sync(&self) {}
    fn close(&self) {}
}

/// Placeholder snapshot service until `services::snapshot_service` is ported.
pub struct UnimplementedSnapshotService;

impl SnapshotServiceApi for UnimplementedSnapshotService {
    fn create_snapshot(
        &self,
        _sandbox_id: &str,
        _request: CreateSnapshotRequest,
    ) -> Result<Snapshot, ApiError> {
        Err(ApiError::not_implemented("snapshot management is not implemented yet"))
    }
    fn list_snapshots(
        &self,
        _request: ListSnapshotsRequest,
    ) -> Result<ListSnapshotsResponse, ApiError> {
        Err(ApiError::not_implemented("snapshot management is not implemented yet"))
    }
    fn get_snapshot(&self, _snapshot_id: &str) -> Result<Snapshot, ApiError> {
        Err(ApiError::not_implemented("snapshot management is not implemented yet"))
    }
    fn delete_snapshot(&self, _snapshot_id: &str) -> Result<(), ApiError> {
