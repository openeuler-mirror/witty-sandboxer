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

/// Build the tenant provider selected by `[tenants]` (`_build_tenant_provider`).
fn build_tenant_provider(config: &AppConfig) -> Option<Arc<dyn TenantProvider>> {
    let tenants = config.tenants.as_ref()?;
    if tenants.provider.as_deref() == Some("http") {
        return Some(Arc::new(HttpTenantProvider::new(HttpTenantProviderConfig {
            endpoint: tenants.endpoint.clone().unwrap_or_default(),
            max_stale_seconds: tenants.max_stale_seconds.unwrap_or(60),
            timeout_seconds: tenants.timeout_seconds.unwrap_or(5),
            auth_header: tenants.auth_header.clone(),
            auth_token: tenants.auth_token.clone(),
        })));
    }

    // File-backed provider. Python's `FileTenantProvider()` reads its well-known
    // config file; the Rust port uses `tenants.config_file` when set.
    let provider = match tenants.config_file.as_deref() {
        Some(path) if !path.trim().is_empty() => {
            FileTenantProvider::from_path(Path::new(path)).unwrap_or_else(|err| {
                tracing::warn!(error = %err, "failed to load tenant config file; starting empty");
                FileTenantProvider::new(Vec::new())
            })
        }
        _ => FileTenantProvider::new(Vec::new()),
    };
    Some(Arc::new(provider))
}

/// CORS layer mirroring `CORSMiddleware(allow_origins=["*"], ...)`.
fn cors_layer() -> CorsLayer {
    CorsLayer::new()
        .allow_origin(Any)
        .allow_credentials(true)
        .allow_methods(Any)
        .allow_headers(Any)
        .expose_headers([HeaderName::from_static(
            "open-sandbox-origin",
        )])
}

/// Build the application router (root + `/v1`), matching the Python include order.
fn build_app(config: &'static AppConfig, provider: Option<Arc<dyn TenantProvider>>) -> Router {
    let app = Router::new()
        .route("/health", get(health_check))
        .route("/version", get(version_info))
        .merge(api::router())
        .merge(api::v1_router())
        // Unmatched paths return the standard error envelope.
        .fallback(any(|| async {
            (
                axum::http::StatusCode::NOT_FOUND,
                Json(json!({
                    "code": "GENERAL::NOT_FOUND",
                    "message": "Not Found"
                })),
            )
        }))
        .layer(cors_layer());

    middleware::apply_layers(app, config, provider)
}

async fn shutdown_signal() {
    if let Err(err) = tokio::signal::ctrl_c().await {
        tracing::error!(error = %err, "failed to install Ctrl+C handler");
        return;
    }
    tracing::info!("shutdown signal received");
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    if cli::dispatch(&cli).map_err(|e| -> Box<dyn std::error::Error> { e.into() })? {
        return Ok(());
    }

    let loaded = load_config(cli.config.as_deref())?;
    configure_logging(&loaded.log);
    validate_tenant_config(&loaded)?;
    loaded.validate()?;

    let tenant_provider = build_tenant_provider(&loaded);

    // Interactive confirmation when unauthenticated (mirrors `api_key_confirm`).
    if tenant_provider.is_none() {
        let insecure = std::env::var(INSECURE_SERVER_ENV_VAR).ok();
        if let Err(err) =
            startup_guard::api_key_confirm(loaded.server.api_key.as_deref(), insecure.as_deref())
        {
            tracing::error!(error = %err, "API key startup confirmation failed");
            std::process::exit(1);
        }
    }

    if let Some(provider) = &tenant_provider {
        provider.start();
    }

    let host = loaded.server.host.clone();
    let port = loaded.server.port;
    let _ = config::set_config(loaded);
    let config = config::get_config();

    // TODO(rust-rewrite): lifespan wiring for secure-runtime validation, renew
    // intent consumer, proxy renew coordinator and OTLP metrics setup belongs to
    // the integration modules and is not wired yet.

    let app = build_app(config, tenant_provider.clone());
    let addr: SocketAddr = format!("{host}:{port}").parse()?;
    tracing::info!(%addr, runtime = %config.runtime.runtime_type, "starting OpenSandbox server");

    axum::Server::bind(&addr)
        .serve(app.into_make_service())
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    // Shutdown hooks (mirrors the lifespan teardown).
    if let Some(provider) = &tenant_provider {
        provider.close();
    }
    Ok(())
}
