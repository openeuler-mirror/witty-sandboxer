//! Generic async retry executor (`transport/_async_retry.py`).
//!
//! The Python module wraps an `httpx.AsyncBaseTransport`; Rust adapters call
//! this executor directly around their `reqwest` sends.

use std::future::Future;
use std::time::{Duration, Instant};

use rand::rngs::StdRng;
use rand::SeedableRng;

use crate::exceptions::{SandboxException, SandboxTimeoutException};
use crate::transport::decision::{compute_backoff, should_retry, Outcome};
use crate::transport::retry::{RetryCause, RetryEvent, RetryPolicy};

/// One attempt's result.
pub enum Attempt<T> {
    /// The attempt completed with an outcome plus an optional value.
    Done { outcome: Outcome, value: Option<T> },
    /// The attempt failed with a classified transport error.
    Transport { outcome: Outcome, error: reqwest::Error },
}

/// Execute `attempt` under `policy`, retrying as decided.
pub async fn execute<F, Fut, T>(
    method: &str,
    url: &str,
    policy: &RetryPolicy,
    body_replayable: bool,
    mut attempt: F,
) -> Result<T, SandboxException>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Attempt<T>>,
{
    let started = Instant::now();
    let mut retries_used: u32 = 0;
    let mut previous_sleep = Duration::ZERO;
