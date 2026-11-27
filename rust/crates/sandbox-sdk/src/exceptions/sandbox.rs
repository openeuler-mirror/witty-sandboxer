//! Sandbox-related exception definitions (`exceptions/sandbox.py`).

use std::fmt;

/// Standardized error codes (`SandboxError.CODE` constants).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SandboxErrorCode {
    InternalUnknownError,
    ReadyTimeout,
    Unhealthy,
    InvalidArgument,
    UnexpectedResponse,
    PoolEmpty,
    PoolAcquireFailed,
    PoolStateStoreUnavailable,
    PoolNotRunning,
    PoolDestroyed,
    PoolDestroyIncomplete,
    Timeout,
    Connection,
    RateLimit,
}

impl SandboxErrorCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::InternalUnknownError => "INTERNAL_UNKNOWN_ERROR",
            Self::ReadyTimeout => "READY_TIMEOUT",
            Self::Unhealthy => "UNHEALTHY",
            Self::InvalidArgument => "INVALID_ARGUMENT",
            Self::UnexpectedResponse => "UNEXPECTED_RESPONSE",
            Self::PoolEmpty => "POOL_EMPTY",
            Self::PoolAcquireFailed => "POOL_ACQUIRE_FAILED",
            Self::PoolStateStoreUnavailable => "POOL_STATE_STORE_UNAVAILABLE",
            Self::PoolNotRunning => "POOL_NOT_RUNNING",
            Self::PoolDestroyed => "POOL_DESTROYED",
            Self::PoolDestroyIncomplete => "POOL_DESTROY_INCOMPLETE",
            Self::Timeout => "TIMEOUT",
            Self::Connection => "CONNECTION",
            Self::RateLimit => "RATE_LIMIT",
        }
    }
}

impl fmt::Display for SandboxErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Python `SandboxError(code, message)` value object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SandboxError {
    pub code: SandboxErrorCode,
    pub message: Option<String>,
}

impl SandboxError {
    pub fn new(code: SandboxErrorCode, message: impl Into<Option<String>>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    pub fn with_message(code: SandboxErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: Some(message.into()),
        }
    }
}

/// Base error for every sandbox failure.
#[derive(Debug)]
pub struct SandboxException {
    pub message: Option<String>,
    pub error: SandboxError,
    pub request_id: Option<String>,
    pub is_retryable: bool,
    pub source: Option<Box<dyn std::error::Error + Send + Sync>>,
}

impl SandboxException {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: Some(message.into()),
            error: SandboxError::new(SandboxErrorCode::InternalUnknownError, None),
            request_id: None,
            is_retryable: false,
            source: None,
        }
    }

    pub fn with_error(mut self, error: SandboxError) -> Self {
        self.error = error;
        self
    }

    pub fn with_request_id(mut self, request_id: impl Into<String>) -> Self {
        self.request_id = Some(request_id.into());
        self
    }

    pub fn retryable(mut self, retryable: bool) -> Self {
        self.is_retryable = retryable;
        self
    }

    pub fn with_source(
        mut self,
        source: impl std::error::Error + Send + Sync + 'static,
    ) -> Self {
        self.source = Some(Box::new(source));
        self
    }

    pub fn is_retryable(&self) -> bool {
        self.is_retryable
    }
}

impl fmt::Display for SandboxException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut parts: Vec<String> = Vec::new();
        if let Some(m) = &self.message {
            parts.push(m.clone());
        }
        if let Some(m) = &self.error.message {
            parts.push(format!("[{}] {}", self.error.code.as_str(), m));
        }
        if let Some(id) = &self.request_id {
            parts.push(format!("request_id={id}"));
        }
        f.write_str(&parts.join(" | "))
    }
}

impl std::error::Error for SandboxException {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.source
            .as_ref()
            .map(|b| b.as_ref() as &(dyn std::error::Error + 'static))
    }
}

macro_rules! simple_exception {
    ($name:ident, $code:expr, $default:expr) => {
        #[derive(Debug)]
        pub struct $name(pub SandboxException);

        impl $name {
            pub fn new(message: impl Into<String>) -> Self {
                Self(
                    SandboxException::new(message)
                        .with_error(SandboxError::new($code, None)),
                )
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new($default)
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(f)
            }
        }

        impl std::error::Error for $name {}

        impl From<$name> for SandboxException {
            fn from(value: $name) -> Self {
                value.0
            }
        }
    };
}

simple_exception!(
    SandboxInternalException,
    SandboxErrorCode::InternalUnknownError,
    "internal error"
);
simple_exception!(
    SandboxTimeoutException,
    SandboxErrorCode::Timeout,
    "request timed out"
);
simple_exception!(
    SandboxConnectionException,
    SandboxErrorCode::Connection,
    "connection error"
);
simple_exception!(
    SandboxUnhealthyException,
    SandboxErrorCode::Unhealthy,
    "sandbox is unhealthy"
);
simple_exception!(
    SandboxReadyTimeoutException,
    SandboxErrorCode::ReadyTimeout,
    "sandbox readiness timed out"
);
simple_exception!(
    InvalidArgumentException,
    SandboxErrorCode::InvalidArgument,
    "invalid argument"
);
simple_exception!(
    PoolEmptyException,
    SandboxErrorCode::PoolEmpty,
    "No idle sandbox available and policy is FAIL_FAST"
);
simple_exception!(
    PoolAcquireFailedException,
    SandboxErrorCode::PoolAcquireFailed,
    "Acquire failed due to unusable idle sandbox candidate(s)"
);
simple_exception!(
    PoolStateStoreUnavailableException,
    SandboxErrorCode::PoolStateStoreUnavailable,
    "pool state store unavailable"
);
simple_exception!(
    PoolNotRunningException,
    SandboxErrorCode::PoolNotRunning,
    "Pool is not running"
);
simple_exception!(
    PoolDestroyedException,
    SandboxErrorCode::PoolDestroyed,
    "Pool namespace is destroyed"
);
simple_exception!(
    PoolDestroyIncompleteException,
    SandboxErrorCode::PoolDestroyIncomplete,
    "Pool destroy did not complete"
);

/// HTTP-status carrying API failure.
#[derive(Debug)]
pub struct SandboxApiException {
    pub inner: SandboxException,
    pub status_code: Option<u16>,
    pub response_body: Option<Vec<u8>>,
}

impl SandboxApiException {
    pub fn new(message: impl Into<String>, status_code: Option<u16>) -> Self {
        Self {
            inner: SandboxException::new(message)
                .with_error(SandboxError::new(SandboxErrorCode::UnexpectedResponse, None)),
            status_code,
            response_body: None,
        }
    }

    pub fn with_body(mut self, body: Vec<u8>) -> Self {
        self.response_body = Some(body);
        self
    }
}

impl fmt::Display for SandboxApiException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.status_code {
            Some(code) => write!(f, "{} (status={code})", self.inner),
            None => self.inner.fmt(f),
        }
    }
}

impl std::error::Error for SandboxApiException {}

impl From<SandboxApiException> for SandboxException {
    fn from(value: SandboxApiException) -> Self {
        value.inner
    }
}

/// HTTP 429 failure with optional server-supplied `Retry-After`.
#[derive(Debug)]
pub struct SandboxRateLimitException {
    pub inner: SandboxApiException,
    pub retry_after: Option<std::time::Duration>,
}

impl SandboxRateLimitException {
    pub fn new(message: impl Into<String>) -> Self {
        let message = message.into();
        Self {
            inner: SandboxApiException {
                inner: SandboxException::new(message.clone())
                    .with_error(SandboxError::with_message(SandboxErrorCode::RateLimit, message)),
                status_code: Some(429),
                response_body: None,
            },
            retry_after: None,
        }
    }
}

impl fmt::Display for SandboxRateLimitException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.inner.fmt(f)
    }
}

impl std::error::Error for SandboxRateLimitException {}

impl From<SandboxRateLimitException> for SandboxException {
    fn from(value: SandboxRateLimitException) -> Self {
        value.inner.inner
    }
}
