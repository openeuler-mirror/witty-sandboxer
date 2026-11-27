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
    }

    pub fn bad_request(message: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, DEFAULT_ERROR_CODE, message)
    }

    pub fn bad_request_with_code(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, code, message)
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new(StatusCode::NOT_FOUND, "NOT_FOUND", message)
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        Self::new(StatusCode::CONFLICT, "CONFLICT", message)
    }

    pub fn unauthorized(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(StatusCode::UNAUTHORIZED, code, message)
    }

    pub fn not_implemented(message: impl Into<String>) -> Self {
        Self::new(StatusCode::NOT_IMPLEMENTED, DEFAULT_ERROR_CODE, message)
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::new(StatusCode::INTERNAL_SERVER_ERROR, DEFAULT_ERROR_CODE, message)
    }
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}", self.code, self.message)
    }
}

impl std::error::Error for ApiError {}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = ErrorResponse {
            code: self.code,
            message: self.message,
        };
        (self.status, Json(body)).into_response()
    }
}

impl From<crate::services::diagnostics::DiagnosticResult> for ApiError {
    fn from(_result: crate::services::diagnostics::DiagnosticResult) -> Self {
        // Diagnostic results are successes; this conversion exists only so
        // helper signatures that return `Result<T, ApiError>` compose cleanly.
        ApiError::internal("unexpected diagnostic conversion")
    }
}
