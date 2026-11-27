//! Generic blocking retry executor (`transport/_sync_retry.py`).

use std::thread::sleep;
use std::time::{Duration, Instant};

use rand::rngs::StdRng;
use rand::SeedableRng;

use crate::exceptions::SandboxException;
use crate::transport::decision::{compute_backoff, should_retry, Outcome};
use crate::transport::retry::{RetryEvent, RetryPolicy};

/// One synchronous attempt's result.
pub enum SyncAttempt<T> {
    Done { outcome: Outcome, value: Option<T> },
    Transport { outcome: Outcome, error: reqwest::Error },
}

/// Execute `attempt` under `policy`, sleeping between retries.
pub fn execute<F, T>(
    method: &str,
    url: &str,
    policy: &RetryPolicy,
    body_replayable: bool,
    mut attempt: F,
) -> Result<T, SandboxException>
where
    F: FnMut() -> SyncAttempt<T>,
{
