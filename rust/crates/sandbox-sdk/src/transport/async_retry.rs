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
    let mut rng = StdRng::from_entropy();
    let mut last_error: Option<SandboxException> = None;

    loop {
        let outcome = match attempt().await {
            Attempt::Done { outcome, value } => {
                let retry = should_retry(
                    method,
                    &outcome,
                    retries_used,
                    policy,
                    started.elapsed(),
                    false,
                    body_replayable,
                );
                if !retry {
                    return match value {
                        Some(value) => Ok(value),
                        None => Err(last_error.unwrap_or_else(|| {
                            SandboxException::new("unexpected empty response")
                        })),
                    };
                }
                outcome
            }
            Attempt::Transport { outcome, error } => {
                let exception = classify_to_exception(error);
                if !should_retry(
                    method,
                    &outcome,
                    retries_used,
                    policy,
                    started.elapsed(),
                    false,
                    body_replayable,
                ) {
                    return Err(exception);
                }
                last_error = Some(exception);
                outcome
            }
        };

        retries_used += 1;
        let backoff = compute_backoff(retries_used - 1, policy, previous_sleep, &mut rng);
        previous_sleep = backoff;
        if let Some(hook) = &policy.on_retry {
            hook(&RetryEvent {
                attempt: retries_used + 1,
                retries_used,
                method: method.to_string(),
                url: url.to_string(),
                cause: outcome.cause,
                status_code: outcome.status_code,
                backoff,
                request_id: None,
            });
        }
        tokio::time::sleep(backoff).await;
    }
}

fn classify_to_exception(error: reqwest::Error) -> SandboxException {
    use crate::transport::classify::classify_transport_exception;
    let outcome = classify_transport_exception(&error);
    match outcome.cause {
        RetryCause::ReadTimeout | RetryCause::WriteTimeout => {
            SandboxTimeoutException::new(format!("request timed out: {error}")).into()
        }
        _ => crate::exceptions::SandboxConnectionException::new(format!(
            "transport error: {error}"
        ))
        .into(),
    }
}
