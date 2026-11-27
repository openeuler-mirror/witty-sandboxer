//! Shared API error type and axum response conversion.
//!
//! Python handlers raise `HTTPException(detail={"code", "message"})`; the
//! server flattens that into the standard error schema. The Rust port mirrors
//! this with `ApiError`, whose `IntoResponse` emits `{ "code", "message" }`.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;

use crate::api::schema::ErrorResponse;

pub const DEFAULT_ERROR_CODE: &str = "GENERAL::UNKNOWN_ERROR";
pub const DEFAULT_ERROR_MESSAGE: &str = "An unexpected error occurred.";

#[derive(Debug, Clone)]
pub struct ApiError {
    pub status: StatusCode,
    pub code: String,
    pub message: String,
}

impl ApiError {
    pub fn new(status: StatusCode, code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            status,
            code: code.into(),
            message: message.into(),
        }
