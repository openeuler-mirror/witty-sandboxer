//! Port of `opensandbox/adapters/converter/exception_converter.py`.
//!
//! Maps HTTP status + error envelope (`code` / `message`) onto the SDK
//! exception hierarchy.

use std::time::Duration;

use serde::Deserialize;

use crate::exceptions::{
    SandboxApiException, SandboxError, SandboxErrorCode, SandboxException, SandboxRateLimitException,
};

#[derive(Debug, Deserialize)]
struct ErrorEnvelope {
    #[serde(default)]
    code: Option<String>,
    #[serde(default)]
    message: Option<String>,
}

pub struct ExceptionConverter;

impl ExceptionConverter {
    /// Build the exception for a non-2xx response body.
    pub fn from_response(
        status: u16,
        body: Vec<u8>,
        retry_after: Option<String>,
    ) -> SandboxException {
        let envelope: Option<ErrorEnvelope> = serde_json::from_slice(&body).ok();
        let code = envelope
            .as_ref()
            .and_then(|value| value.code.as_deref())
            .and_then(SandboxErrorCode::from_code)
            .unwrap_or_else(|| Self::default_code(status));
        let message = envelope
            .as_ref()
            .and_then(|value| value.message.clone())
            .unwrap_or_else(|| format!("HTTP {status}"));
        let error = SandboxError::new(code, message.clone());

        if status == 429 {
            let api = SandboxApiException::new(message, Some(status))
                .with_body(body)
                .with_error(error);
            let retry_after = retry_after.and_then(|value| parse_retry_after(&value));
            return SandboxRateLimitException {
                inner: api,
                retry_after,
            }
            .into();
        }

        SandboxApiException::new(message, Some(status))
            .with_body(body)
            .with_error(error)
            .into()
    }

    fn default_code(status: u16) -> SandboxErrorCode {
        match status {
            400 | 422 => SandboxErrorCode::InvalidArgument,
            401 | 403 => SandboxErrorCode::InternalUnknownError,
            404 => SandboxErrorCode::InternalUnknownError,
            _ => SandboxErrorCode::InternalUnknownError,
        }
    }
