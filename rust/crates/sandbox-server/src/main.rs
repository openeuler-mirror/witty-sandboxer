//! Server binary entry point (`main.py` + uvicorn bootstrap).
//!
//! Python builds the FastAPI app at import time (middleware, routers,
//! exception handler, `/health`, `/version`) and serves it with uvicorn. The
//! Rust port builds the equivalent axum router explicitly in `main`, applies
//! the shared middleware stack, then serves it with graceful shutdown.

use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use axum::http::HeaderName;
use axum::routing::{get, any};
use axum::{Json, Router};
use clap::Parser;
use serde_json::json;
use tower_http::cors::{Any, CorsLayer};

use sandbox_server::api;
use sandbox_server::cli::{self, Cli};
use sandbox_server::config::{self, load_config, AppConfig};
use sandbox_server::logging_config::configure_logging;
use sandbox_server::middleware;
use sandbox_server::services::constants::OPEN_SANDBOX_ORIGIN_HEADER;
use sandbox_server::startup_guard::{self, INSECURE_SERVER_ENV_VAR};
use sandbox_server::tenants::file_provider::FileTenantProvider;
use sandbox_server::tenants::http_provider::{HttpTenantProvider, HttpTenantProviderConfig};
use sandbox_server::tenants::provider::TenantProvider;
use sandbox_server::tenants::validate_tenant_config;
use sandbox_server::PACKAGE_VERSION;

/// `GET /health`
async fn health_check() -> Json<serde_json::Value> {
    Json(json!({ "status": "healthy" }))
}

/// `GET /version` — deployed server package version.
async fn version_info() -> Json<serde_json::Value> {
    Json(json!({ "version": PACKAGE_VERSION }))
}

