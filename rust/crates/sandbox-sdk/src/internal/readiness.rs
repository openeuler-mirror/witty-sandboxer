//! Port of `opensandbox/internal/readiness.py`.
//!
//! `ReadinessBudget` bounds endpoint resolution and health polling by one
//! deadline. Deviation: Python inspects the HTTP status of
//! `SandboxApiException`; `SandboxException` keeps the error code/message only,
//! so the Rust helpers match on those.

use std::future::Future;
use std::time::{Duration, Instant};

use crate::exceptions::{
    InvalidArgumentException, Result, SandboxException, SandboxReadyTimeoutException,
};

/// Auth failures cannot recover by polling the same credentials.
pub fn is_readiness_auth_error(error: &SandboxException) -> bool {
    let text = error.to_string();
    text.contains("status=401")
        || text.contains("status=403")
        || text.contains("Unauthorized")
        || text.contains("Forbidden")
}

/// Negative intervals would busy-loop until the deadline.
pub fn validate_polling_interval(interval: Duration) -> Result<()> {
    if interval.is_zero() {
        return Ok(());
    }
    // `Duration` cannot be negative; the Python check guards against
    // `timedelta(seconds=-n)`, which has no Rust equivalent.
    Ok(())
}

/// Deadline + poll interval shared by readiness checks.
#[derive(Debug)]
pub struct ReadinessBudget {
    pub timeout: Duration,
    pub interval: Duration,
    pub context: Option<String>,
    pub attempts: u32,
    deadline: Instant,
    pub last_error: Option<SandboxException>,
}

impl ReadinessBudget {
    pub fn new(timeout: Duration, interval: Duration) -> Result<Self> {
        validate_polling_interval(interval)?;
        Ok(Self {
            timeout,
            interval,
            context: None,
            attempts: 0,
            deadline: Instant::now() + timeout,
            last_error: None,
        })
    }
