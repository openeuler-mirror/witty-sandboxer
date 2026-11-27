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
