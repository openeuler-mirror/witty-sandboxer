//! Port of `opensandbox/pool_types.py`.
//!
//! Pool enums, config records and state-store traits shared by the sync and
//! async pools, the reconcilers and the Redis/in-memory stores.

use std::time::Duration;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Policy used when an acquire cannot be served from idle entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcquirePolicy {
    /// Fail with `PoolEmptyException` instead of creating directly.
    Strict,
    /// Create directly when idle entries are exhausted.
    Fallthrough,
    /// Retry the store a few times before falling through.
    Retry,
}

pub fn effective_max_idle_attempts(policy: AcquirePolicy, max_acquire_retries: i32) -> i32 {
    match policy {
        AcquirePolicy::Strict => max_acquire_retries.max(1),
        AcquirePolicy::Fallthrough => 1,
        AcquirePolicy::Retry => max_acquire_retries.max(1),
    }
}

pub fn policy_falls_through_to_direct_create(policy: AcquirePolicy) -> bool {
    matches!(policy, AcquirePolicy::Fallthrough | AcquirePolicy::Retry)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoolState {
    NotStarted,
    Running,
    Stopping,
    Stopped,
    Destroyed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoolLifecycleState {
    Created,
    Starting,
    Running,
    Stopping,
    Stopped,
    Destroyed,
}
