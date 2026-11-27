//! Pure retry-decision and backoff helpers (`transport/_decision.py`).

use std::time::Duration;

use chrono::{DateTime, Utc};
use rand::Rng;

use crate::transport::retry::{is_idempotent_method, JitterMode, RetryCause, RetryPolicy};

/// Classifier-friendly view of one request/response cycle.
#[derive(Debug, Clone, Copy)]
pub struct Outcome {
    pub is_transport_error: bool,
    pub status_code: Option<u16>,
    pub is_pre_send: bool,
    pub is_opaque_transport: bool,
    pub cause: RetryCause,
}

impl Default for Outcome {
    fn default() -> Self {
        Self {
            is_transport_error: false,
            status_code: None,
            is_pre_send: false,
            is_opaque_transport: false,
            cause: RetryCause::StatusOther,
        }
    }
}

/// Decide whether to retry.
#[allow(clippy::too_many_arguments)]
pub fn should_retry(
    method: &str,
    outcome: &Outcome,
    retries_used: u32,
    policy: &RetryPolicy,
    elapsed: Duration,
    cancelled: bool,
    body_replayable: bool,
) -> bool {
    if retries_used >= policy.max_retries {
        return false;
    }
    if let Some(deadline) = policy.overall_deadline {
        if elapsed >= deadline {
            return false;
        }
    }
    if cancelled {
        return false;
    }

    let idempotent = is_idempotent_method(method);

    if outcome.is_transport_error {
        if outcome.is_pre_send {
            if !body_replayable && retries_used >= 1 {
                return false;
            }
            return true;
        }
        return idempotent;
    }

    let status = match outcome.status_code {
        Some(s) => s,
        None => return false,
    };
    if !body_replayable {
        return false;
    }
    policy.retryable_statuses_for(method).contains(&status)
}

/// Backoff sleep for retry `retry_index` (0-based).
pub fn compute_backoff<R: Rng>(
    retry_index: u32,
    policy: &RetryPolicy,
    previous_sleep: Duration,
    rng: &mut R,
) -> Duration {
    let max_s = policy.max_backoff.as_secs_f64();
    let base_s = policy.initial_backoff.as_secs_f64();
    let m = policy.backoff_multiplier;

    let exp_s = if base_s > 0.0 {
        max_s.min(base_s * m.powi(retry_index as i32))
    } else {
        0.0
    };

    let sleep_s = match policy.jitter {
        JitterMode::None => exp_s,
        JitterMode::Full => {
            if exp_s > 0.0 {
                rng.gen_range(0.0..exp_s)
            } else {
                0.0
            }
        }
        JitterMode::Decorrelated => {
            let prev_s = previous_sleep.as_secs_f64();
            if retry_index == 0 || prev_s <= 0.0 {
                base_s.min(max_s)
            } else {
                let upper = max_s.min(prev_s * m);
                let lower = base_s;
                if upper < lower {
                    upper
                } else {
                    rng.gen_range(lower..upper)
                }
            }
        }
    };

    Duration::from_secs_f64(sleep_s.max(0.0))
}

/// Fixed operational ceiling for server-supplied `Retry-After`.
pub const RETRY_AFTER_CAP: Duration = Duration::from_secs(60);
const MAX_RETRY_AFTER_SECONDS: u64 = 100 * 365 * 24 * 3600;

/// Parse a `Retry-After` header (delta-seconds or HTTP-date).
pub fn parse_retry_after(header_value: Option<&str>, now: Option<DateTime<Utc>>) -> Option<Duration> {
    let raw = header_value?.trim();
    if raw.is_empty() {
        return None;
    }
    if let Ok(seconds) = raw.parse::<i64>() {
        if seconds < 0 {
            return Some(Duration::from_secs(0));
        }
        return Some(Duration::from_secs(
            (seconds as u64).min(MAX_RETRY_AFTER_SECONDS),
        ));
    }
    let parsed = DateTime::parse_from_rfc2822(raw).ok()?;
    let reference = now.unwrap_or_else(Utc::now);
    let delta = parsed.with_timezone(&Utc) - reference;
    if delta.num_seconds() < 0 {
        return Some(Duration::from_secs(0));
    }
    delta.to_std().ok()
}

/// Cap `retry_after` at the fixed 60-second ceiling.
pub fn apply_retry_after_cap(retry_after: Option<Duration>) -> Option<Duration> {
    retry_after.map(|d| d.min(RETRY_AFTER_CAP))
}
