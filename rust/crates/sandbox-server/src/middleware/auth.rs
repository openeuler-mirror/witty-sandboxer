//! Authentication middleware (`middleware/auth.py`).
//!
//! Supports single-tenant (server.api_key) and multi-tenant (TenantProvider)
//! modes. Exempt paths and the strict proxy-path shape mirror the Python rules.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::Router;
use once_cell::sync::Lazy;
use regex::Regex;

use crate::config::AppConfig;
use crate::tenants::context::CurrentTenant;
use crate::tenants::provider::TenantProvider;

pub const SANDBOX_API_KEY_HEADER: &str = "OPEN-SANDBOX-API-KEY";

pub const EXEMPT_PATHS: &[&str] = &["/health", "/version", "/docs", "/redoc", "/openapi.json"];

static PROXY_PATH_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^(/v1)?/sandboxes/[^/]+/proxy/\d+(/|$)").unwrap());

#[derive(Clone)]
pub struct AuthState {
    pub config: &'static AppConfig,
    pub tenant_provider: Option<Arc<dyn TenantProvider>>,
}

fn is_proxy_path(path: &str) -> bool {
    if path.contains("..") {
        return false;
    }
    PROXY_PATH_RE.is_match(path)
}

fn valid_api_keys(config: &AppConfig) -> std::collections::HashSet<String> {
    match &config.server.api_key {
        Some(key) if !key.trim().is_empty() => {
            let mut set = std::collections::HashSet::new();
            set.insert(key.clone());
            set
        }
        _ => std::collections::HashSet::new(),
    }
}

fn json_error(status: StatusCode, code: &str, message: &str) -> Response {
    (
        status,
        axum::Json(serde_json::json!({ "code": code, "message": message })),
    )
        .into_response()
}

pub async fn auth_middleware(
    axum::extract::State(state): axum::extract::State<AuthState>,
    mut request: Request<Body>,
    next: Next<Body>,
) -> Response {
    let path = request.uri().path().to_string();

    if EXEMPT_PATHS.iter().any(|exempt| path.starts_with(exempt)) {
        return next.run(request).await;
    }

    let is_multi_tenant = state.tenant_provider.is_some();
    if is_proxy_path(&path) && !is_multi_tenant {
        return next.run(request).await;
    }

    let valid_keys = valid_api_keys(state.config);
    if !is_multi_tenant && valid_keys.is_empty() {
        return next.run(request).await;
    }

    let api_key = request
        .headers()
        .get(SANDBOX_API_KEY_HEADER)
        .and_then(|v| v.to_str().ok())
        .map(|v| v.to_string());

    let Some(api_key) = api_key else {
        return json_error(
            StatusCode::UNAUTHORIZED,
            "MISSING_API_KEY",
            &format!(
                "Authentication credentials are missing. Provide API key via {SANDBOX_API_KEY_HEADER} header."
            ),
        );
    };

    if let Some(provider) = &state.tenant_provider {
        match provider.lookup(&api_key) {
            Ok(Some(tenant)) => {
                request.extensions_mut().insert(CurrentTenant(tenant));
            }
            Ok(None) => {
                return json_error(
                    StatusCode::UNAUTHORIZED,
                    "INVALID_API_KEY",
                    "Authentication credentials are invalid. Check your API key and try again.",
                );
            }
            Err(_) => {
                return json_error(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "TENANT_PROVIDER_UNAVAILABLE",
                    "Tenant authentication service is temporarily unavailable.",
                );
            }
        }
    } else if !valid_keys.contains(&api_key) {
        return json_error(
            StatusCode::UNAUTHORIZED,
            "INVALID_API_KEY",
            "Authentication credentials are invalid. Check your API key and try again.",
        );
    }

    next.run(request).await
}

pub fn layer(
    router: Router,
    config: &'static AppConfig,
    tenant_provider: Option<Arc<dyn TenantProvider>>,
) -> Router {
    router.layer(middleware::from_fn_with_state(
        AuthState {
            config,
            tenant_provider,
        },
        auth_middleware,
    ))
}
