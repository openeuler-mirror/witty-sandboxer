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

