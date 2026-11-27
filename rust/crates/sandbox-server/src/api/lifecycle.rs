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
        Err(ApiError::not_implemented("snapshot management is not implemented yet"))
    }
}

static SNAPSHOT_SERVICE: OnceLock<Arc<dyn SnapshotServiceApi>> = OnceLock::new();

fn snapshot_service() -> &'static Arc<dyn SnapshotServiceApi> {
    SNAPSHOT_SERVICE.get_or_init(|| Arc::new(UnimplementedSnapshotService))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ListSandboxesQuery {
    #[serde(default)]
    state: Option<String>,
    #[serde(default)]
    metadata: Option<String>,
    #[serde(default = "default_page")]
    page: u32,
    #[serde(default = "default_page_size")]
    page_size: u32,
}

fn default_page() -> u32 {
    1
}
fn default_page_size() -> u32 {
    20
}

fn parse_metadata_filter(metadata: &str) -> Result<std::collections::BTreeMap<String, String>, ApiError> {
    let mut map = std::collections::BTreeMap::new();
    for pair in metadata.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (k, v) = pair.split_once('=').ok_or_else(|| {
            ApiError::bad_request_with_code(
                "INVALID_METADATA_FORMAT",
                format!("Invalid metadata format: '{pair}'"),
            )
        })?;
        map.insert(k.to_string(), v.to_string());
    }
    Ok(map)
}

pub async fn create_sandbox(
    Json(request): Json<CreateSandboxRequest>,
) -> Result<impl IntoResponse, ApiError> {
    request.validate().map_err(ApiError::bad_request)?;
    crate::extensions::validation::validate_extensions(request.extensions.as_ref())?;
    let response: CreateSandboxResponse = sandbox_service().create_sandbox(request).await?;
    Ok((StatusCode::ACCEPTED, Json(response)))
}

pub async fn list_sandboxes(
    Query(q): Query<ListSandboxesQuery>,
) -> Result<Json<ListSandboxesResponse>, ApiError> {
    let metadata = match q.metadata.as_deref() {
        Some(m) if !m.is_empty() => Some(parse_metadata_filter(m)?),
        _ => None,
    };
    let state = q
        .state
        .as_deref()
        .filter(|s| !s.is_empty())
        .map(|s| s.split(',').map(|v| v.to_string()).collect::<Vec<_>>());
    let request = ListSandboxesRequest {
        filter: SandboxFilter { state, metadata },
        pagination: Some(PaginationRequest {
            page: q.page,
            page_size: q.page_size,
        }),
    };
    Ok(Json(sandbox_service().list_sandboxes(request)?))
}

pub async fn get_sandbox(Path(sandbox_id): Path<String>) -> Result<Json<Sandbox>, ApiError> {
    Ok(Json(sandbox_service().get_sandbox(&sandbox_id)?))
}

pub async fn patch_sandbox_metadata(
    Path(sandbox_id): Path<String>,
    Json(patch): Json<PatchSandboxMetadataRequest>,
) -> Result<Json<Sandbox>, ApiError> {
    Ok(Json(sandbox_service().patch_sandbox_metadata(&sandbox_id, patch)?))
}

pub async fn delete_sandbox(Path(sandbox_id): Path<String>) -> Result<StatusCode, ApiError> {
    sandbox_service().delete_sandbox(&sandbox_id)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn pause_sandbox(Path(sandbox_id): Path<String>) -> Result<StatusCode, ApiError> {
    sandbox_service().pause_sandbox(&sandbox_id)?;
    Ok(StatusCode::ACCEPTED)
}

pub async fn resume_sandbox(Path(sandbox_id): Path<String>) -> Result<StatusCode, ApiError> {
    sandbox_service().resume_sandbox(&sandbox_id)?;
    Ok(StatusCode::ACCEPTED)
}

pub async fn renew_sandbox_expiration(
    Path(sandbox_id): Path<String>,
    Json(request): Json<RenewSandboxExpirationRequest>,
) -> Result<Json<RenewSandboxExpirationResponse>, ApiError> {
    Ok(Json(sandbox_service().renew_expiration(&sandbox_id, request)?))
}

pub async fn create_snapshot(
    Path(sandbox_id): Path<String>,
    request: Option<Json<CreateSnapshotRequest>>,
) -> Result<impl IntoResponse, ApiError> {
    let create_request = request.map(|Json(r)| r).unwrap_or_default();
    let snapshot = snapshot_service().create_snapshot(&sandbox_id, create_request)?;
    Ok((StatusCode::ACCEPTED, Json(snapshot)))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ListSnapshotsQuery {
    #[serde(default)]
    sandbox_id: Option<String>,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    state: Option<String>,
    #[serde(default = "default_page")]
    page: u32,
    #[serde(default = "default_page_size")]
    page_size: u32,
}

pub async fn list_snapshots(
    Query(q): Query<ListSnapshotsQuery>,
) -> Result<Json<ListSnapshotsResponse>, ApiError> {
    let request = ListSnapshotsRequest {
        filter: SnapshotFilter {
            sandbox_id: q.sandbox_id,
            name: q.name,
            state: q.state.map(|s| s.split(',').map(|v| v.to_string()).collect()),
        },
        pagination: Some(PaginationRequest {
            page: q.page,
            page_size: q.page_size,
        }),
    };
    Ok(Json(snapshot_service().list_snapshots(request)?))
}

pub async fn get_snapshot(Path(snapshot_id): Path<String>) -> Result<Json<Snapshot>, ApiError> {
    Ok(Json(snapshot_service().get_snapshot(&snapshot_id)?))
}

pub async fn delete_snapshot(Path(snapshot_id): Path<String>) -> Result<StatusCode, ApiError> {
    snapshot_service().delete_snapshot(&snapshot_id)?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct EndpointQuery {
    #[serde(default)]
    use_server_proxy: bool,
    #[serde(default)]
    expires: Option<i64>,
}

pub async fn get_sandbox_endpoint(
    Path((sandbox_id, port)): Path<(String, u16)>,
    Query(q): Query<EndpointQuery>,
) -> Result<Json<Endpoint>, ApiError> {
    if q.use_server_proxy && q.expires.is_some() {
        return Err(ApiError::bad_request_with_code(
            crate::services::constants::SandboxErrorCodes::INVALID_PARAMETER,
            "use_server_proxy cannot be combined with expires; signed endpoints require the gateway route.",
        ));
    }

    let mut endpoint = sandbox_service().get_endpoint(&sandbox_id, port, false, q.expires, false)?;

    if q.use_server_proxy {
        let eip = crate::config::get_config()
            .server
            .eip
            .clone()
            .unwrap_or_default()
            .trim_end_matches('/')
            .to_string();
        let base = if !eip.is_empty() {
            eip
        } else {
            // Best-effort: without the request URI we cannot reflect the mount
            // prefix. Callers should configure `server.eip` for proxied setups.
            "localhost".to_string()
        };
        let base = base.replace("https://", "").replace("http://", "");
        endpoint.endpoint = format!("{base}/sandboxes/{sandbox_id}/proxy/{port}");
        if let Some(headers) = endpoint.headers.as_mut() {
            headers.retain(|k, _| !k.eq_ignore_ascii_case(crate::services::constants::OPEN_SANDBOX_INGRESS_HEADER));
            if headers.is_empty() {
                endpoint.headers = None;
            }
        }
    }

    Ok(Json(endpoint))
}

/// Assemble the lifecycle router.
pub fn router() -> Router {
    Router::new()
        .route("/sandboxes", post(create_sandbox).get(list_sandboxes))
        .route("/sandboxes/:sandbox_id", get(get_sandbox).delete(delete_sandbox))
        .route("/sandboxes/:sandbox_id/metadata", patch(patch_sandbox_metadata))
        .route("/sandboxes/:sandbox_id/pause", post(pause_sandbox))
        .route("/sandboxes/:sandbox_id/resume", post(resume_sandbox))
        .route(
            "/sandboxes/:sandbox_id/renew-expiration",
            post(renew_sandbox_expiration),
        )
        .route("/sandboxes/:sandbox_id/snapshots", post(create_snapshot))
        .route("/snapshots", get(list_snapshots))
        .route("/snapshots/:snapshot_id", get(get_snapshot).delete(delete_snapshot))
        .route(
            "/sandboxes/:sandbox_id/endpoints/:port",
            get(get_sandbox_endpoint),
        )
}
