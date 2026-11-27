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
    let started = Instant::now();
    let mut retries_used: u32 = 0;
    let mut previous_sleep = Duration::ZERO;
    let mut rng = StdRng::from_entropy();

    loop {
        let outcome = match attempt() {
            SyncAttempt::Done { outcome, value } => {
                if !should_retry(
                    method,
                    &outcome,
                    retries_used,
                    policy,
                    started.elapsed(),
                    false,
                    body_replayable,
                ) {
                    return value.ok_or_else(|| SandboxException::new("unexpected empty response"));
                }
                outcome
            }
            SyncAttempt::Transport { outcome, error } => {
                let exception = crate::exceptions::SandboxConnectionException::new(format!(
                    "transport error: {error}"
                ));
                if !should_retry(
                    method,
                    &outcome,
                    retries_used,
                    policy,
                    started.elapsed(),
                    false,
                    body_replayable,
                ) {
                    return Err(exception.into());
                }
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
        sleep(backoff);
    }
}
