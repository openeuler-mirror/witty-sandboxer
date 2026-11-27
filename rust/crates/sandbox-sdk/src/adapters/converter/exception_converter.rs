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
