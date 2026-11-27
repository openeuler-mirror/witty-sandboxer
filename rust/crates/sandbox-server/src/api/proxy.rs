//! Transparent proxy to sandbox services (`api/proxy.py`).
//!
//! HTTP proxying is implemented with `reqwest`. The WebSocket relay (client and
//! backend message pumping, close-code translation) is tracked as a follow-up
//! and currently returns 501.

use std::collections::HashSet;

use axum::body::Body;
use axum::extract::{Path, Request};
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::any;
use axum::Router;
use once_cell::sync::Lazy;

use crate::api::error::ApiError;
use crate::services::factory::sandbox_service;

pub const ACCESS_RENEW_HEADER: &str = "opensandbox-access-renew";
pub const ACCESS_RENEW_SKIP_VALUE: &str = "skip";

pub static HOP_BY_HOP_HEADERS: Lazy<HashSet<&'static str>> = Lazy::new(|| {
    [
        "connection",
        "keep-alive",
        "proxy-authenticate",
        "proxy-authorization",
        "te",
        "trailer",
        "transfer-encoding",
        "upgrade",
    ]
    .into_iter()
    .collect()
});

pub static SERVER_GENERATED_RESPONSE_HEADERS: Lazy<HashSet<&'static str>> =
    Lazy::new(|| ["content-length", "date", "server"].into_iter().collect());

pub static PROXY_CONTROL_HEADERS: Lazy<HashSet<&'static str>> = Lazy::new(|| {
    [ACCESS_RENEW_HEADER, "host", "content-length"].into_iter().collect()
});

pub static SENSITIVE_HEADERS: Lazy<HashSet<&'static str>> = Lazy::new(|| {
    [
        "authorization",
        "cookie",
        "x-api-key",
        "open-sandbox-api-key",
    ]
    .into_iter()
    .collect()
});

pub static FORWARDED_HEADERS: Lazy<HashSet<&'static str>> = Lazy::new(|| {
    ["x-forwarded-for", "x-forwarded-host", "x-forwarded-proto", "x-real-ip"]
        .into_iter()
        .collect()
});

/// Filter incoming proxy headers: drop hop-by-hop and proxy-control headers.
pub fn filter_proxy_headers(headers: &HeaderMap) -> HeaderMap {
    let mut out = HeaderMap::new();
    for (name, value) in headers.iter() {
        let key = name.as_str().to_ascii_lowercase();
        if HOP_BY_HOP_HEADERS.contains(key.as_str())
            || PROXY_CONTROL_HEADERS.contains(key.as_str())
        {
            continue;
        }
        out.insert(name.clone(), value.clone());
    }
    out
}

fn build_proxy_target_url(base: &str, path: &str) -> String {
    let base = base.trim_end_matches('/');
    if path.is_empty() {
        base.to_string()
    } else {
        format!("{base}/{}", path.trim_start_matches('/'))
    }
}

/// Proxy one HTTP request to the sandbox endpoint on `port`.
pub async fn proxy_sandbox_endpoint_request(
    Path((sandbox_id, port, rest)): Path<(String, u16, String)>,
    request: Request<Body>,
) -> Result<Response, ApiError> {
    let (parts, body) = request.into_parts();
    if parts.method == Method::CONNECT {
        return Err(ApiError::internal("CONNECT is not supported through the proxy"));
    }
    if is_websocket_upgrade(&parts.headers) {
        return Err(ApiError::not_implemented(
            "WebSocket proxying is not implemented yet",
        ));
    }

    let endpoint = sandbox_service().get_endpoint(&sandbox_id, port, true, None, false)?;
    let target = build_proxy_target_url(&endpoint.endpoint, &rest);

    let body_bytes = axum::body::to_bytes(body, 64 * 1024 * 1024)
        .await
        .map_err(|e| ApiError::bad_request(format!("failed to read request body: {e}")))?;

    let client = reqwest::Client::new();
    let method = reqwest::Method::from_bytes(parts.method.as_str().as_bytes())
        .map_err(|e| ApiError::internal(format!("invalid method: {e}")))?;
    let mut builder = client.request(method, &target).body(body_bytes.to_vec());
    for (name, value) in filter_proxy_headers(&parts.headers).iter() {
        builder = builder.header(name.as_str(), value.as_bytes());
    }

    let backend = builder
        .send()
        .await
        .map_err(|e| ApiError::internal(format!("upstream request failed: {e}")))?;

    let status = StatusCode::from_u16(backend.status().as_u16())
        .unwrap_or(StatusCode::BAD_GATEWAY);
    let mut response_headers = HeaderMap::new();
    for (name, value) in backend.headers().iter() {
        let key = name.as_str().to_ascii_lowercase();
        if SERVER_GENERATED_RESPONSE_HEADERS.contains(key.as_str()) {
            continue;
        }
        if let (Ok(hn), Ok(hv)) = (
            HeaderName::from_bytes(name.as_str().as_bytes()),
            HeaderValue::from_bytes(value.as_bytes()),
        ) {
            response_headers.insert(hn, hv);
        }
    }

    let bytes = backend
        .bytes()
        .await
        .map_err(|e| ApiError::internal(format!("failed to read upstream body: {e}")))?;

    Ok((status, response_headers, bytes).into_response())
}

pub async fn proxy_sandbox_endpoint_root(
    Path((sandbox_id, port)): Path<(String, u16)>,
    request: Request<Body>,
) -> Result<Response, ApiError> {
    proxy_sandbox_endpoint_request(Path((sandbox_id, port, String::new())), request).await
}

fn is_websocket_upgrade(headers: &HeaderMap) -> bool {
    headers
        .get(axum::http::header::UPGRADE)
        .and_then(|v| v.to_str().ok())
        .map(|v| v.eq_ignore_ascii_case("websocket"))
        .unwrap_or(false)
}

/// Internal helper used by other routes to proxy JSON requests (e.g. policy).
pub async fn proxy_http_request(
    sandbox_id: &str,
    port: u16,
    path: &str,
    method: Method,
    body: Option<Vec<u8>>,
) -> Result<Response, ApiError> {
    let endpoint = sandbox_service().get_endpoint(sandbox_id, port, true, None, false)?;
    let target = build_proxy_target_url(&endpoint.endpoint, path);
    let client = reqwest::Client::new();
    let reqwest_method = reqwest::Method::from_bytes(method.as_str().as_bytes())
        .map_err(|e| ApiError::internal(format!("invalid method: {e}")))?;
    let mut builder = client.request(reqwest_method, &target);
    if let Some(body) = body {
        builder = builder.body(body);
    }
    let backend = builder
        .send()
        .await
        .map_err(|e| ApiError::internal(format!("upstream request failed: {e}")))?;
    let status = StatusCode::from_u16(backend.status().as_u16())
        .unwrap_or(StatusCode::BAD_GATEWAY);
    let bytes = backend
        .bytes()
        .await
        .map_err(|e| ApiError::internal(format!("failed to read upstream body: {e}")))?;
    Ok((status, bytes).into_response())
}

pub fn router() -> Router {
    // NOTE: WebSocket routes return 501 (see handler); HTTP is fully proxied.
    Router::new()
        .route("/sandboxes/:sandbox_id/proxy/:port", any(proxy_sandbox_endpoint_root))
        .route(
            "/sandboxes/:sandbox_id/proxy/:port/*rest",
            any(proxy_sandbox_endpoint_request),
        )
}
