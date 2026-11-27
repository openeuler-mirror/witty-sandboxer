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
