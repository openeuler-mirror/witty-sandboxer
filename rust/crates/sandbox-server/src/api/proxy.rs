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
